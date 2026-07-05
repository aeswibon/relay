import Foundation

@MainActor
final class RelayClient {
    private var webSocket: URLSessionWebSocketTask?
    private var session: URLSession?
    private var receiveTask: Task<Void, Never>?
    private var seq: Int64 = 0
    private var onMessage: ((DaemonMessage) -> Void)?
    private var onState: ((ConnectionState) -> Void)?

    func connect(url: URL, onMessage: @escaping (DaemonMessage) -> Void, onState: @escaping (ConnectionState) -> Void) {
        disconnect()
        self.onMessage = onMessage
        self.onState = onState
        onState(.connecting)
        let config = URLSessionConfiguration.default
        config.waitsForConnectivity = true
        let urlSession = URLSession(configuration: config)
        session = urlSession
        let task = urlSession.webSocketTask(with: url)
        webSocket = task
        task.resume()
        receiveTask = Task { await receiveLoop() }
    }

    func disconnect() {
        receiveTask?.cancel()
        receiveTask = nil
        webSocket?.cancel(with: .goingAway, reason: nil)
        webSocket = nil
        session?.invalidateAndCancel()
        session = nil
        onState?(.disconnected)
    }

    func send(_ message: ClientMessage) async throws {
        guard let webSocket else { throw RelayClientError.notConnected }
        seq += 1
        let envelope = Envelope(
            v: 1,
            seq: seq,
            ts: Int64(Date().timeIntervalSince1970 * 1000),
            msg: message
        )
        let data = try JSONEncoder().encode(envelope)
        guard let text = String(data: data, encoding: .utf8) else { throw RelayClientError.encodingFailed }
        try await webSocket.send(.string(text))
    }

    private func receiveLoop() async {
        guard let webSocket else { return }
        while !Task.isCancelled {
            do {
                let message = try await webSocket.receive()
                switch message {
                case let .string(text): handle(text)
                case let .data(data):
                    if let text = String(data: data, encoding: .utf8) { handle(text) }
                @unknown default: break
                }
            } catch {
                if !Task.isCancelled { onState?(.failed(error.localizedDescription)) }
                break
            }
        }
    }

    private func handle(_ text: String) {
        guard let data = text.data(using: .utf8) else { return }
        let decoder = JSONDecoder()
        decoder.dateDecodingStrategy = .custom { decoder in
            let container = try decoder.singleValueContainer()
            let str = try container.decode(String.self)
            let fmt = ISO8601DateFormatter()
            fmt.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
            if let date = fmt.date(from: str) { return date }
            fmt.formatOptions = [.withInternetDateTime]
            if let date = fmt.date(from: str) { return date }
            throw DecodingError.dataCorruptedError(in: container, debugDescription: "Invalid date")
        }
        guard let envelope = try? decoder.decode(Envelope<DaemonMessage>.self, from: data) else { return }
        if case .hello = envelope.msg { onState?(.connected) }
        onMessage?(envelope.msg)
    }
}

enum RelayClientError: LocalizedError {
    case notConnected, encodingFailed
    var errorDescription: String? {
        switch self {
        case .notConnected: return "Not connected"
        case .encodingFailed: return "Encoding failed"
        }
    }
}
