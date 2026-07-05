import Foundation
import Observation

@Observable
@MainActor
final class RelayConnection {
    var settings: AppSettings
    var connectionState: ConnectionState = .disconnected
    var sessions: [SessionSummary] = []
    var terminalText: [UUID: String] = [:]
    var lastError: String?

    private let client = RelayClient()

    init() { settings = KeychainService.loadSettings() }

    var isConfigured: Bool {
        !settings.host.isEmpty && settings.port > 0 && !settings.token.isEmpty
    }

    func saveSettings() { KeychainService.saveSettings(settings) }

    func connectIfNeeded() async {
        guard isConfigured else { return }
        if case .connected = connectionState { return }
        if case .connecting = connectionState { return }
        await reconnect()
    }

    func reconnect() async {
        guard let url = settings.webSocketURL else {
            connectionState = .failed("Invalid URL")
            return
        }
        client.connect(url: url, onMessage: { [weak self] msg in
            Task { @MainActor in self?.handle(msg) }
        }, onState: { [weak self] state in
            Task { @MainActor in self?.connectionState = state }
        })
    }

    func disconnect() {
        client.disconnect()
        connectionState = .disconnected
    }

    func refreshSessions() async { try? await client.send(.listSessions) }

    func createSession(name: String, command: String? = nil) async {
        try? await client.send(.createSession(name: name, command: command))
    }

    func openSession(_ session: SessionSummary) async {
        if terminalText[session.id] == nil { terminalText[session.id] = "" }
        try? await client.send(.attachSession(sessionId: session.id))
    }

    func sendInput(_ text: String, to sessionId: UUID) async {
        let payload = text.hasSuffix("\n") ? text : text + "\n"
        try? await client.send(.terminalInput(TerminalInputPayload(sessionId: sessionId, data: payload)))
    }

    private func handle(_ message: DaemonMessage) {
        switch message {
        case let .sessionList(items):
            sessions = items.sorted { $0.createdAt > $1.createdAt }
        case let .sessionCreated(session):
            if !sessions.contains(where: { $0.id == session.id }) {
                sessions.insert(session, at: 0)
            }
            Task { await openSession(session) }
        case let .sessionExited(sessionId, _):
            if let i = sessions.firstIndex(where: { $0.id == sessionId }) {
                let s = sessions[i]
                sessions[i] = SessionSummary(id: s.id, name: s.name, kind: s.kind, state: .exited, cwd: s.cwd, createdAt: s.createdAt)
            }
        case let .terminalOutput(payload):
            appendTerminalOutput(payload)
        case let .error(_, message):
            lastError = message
        case .hello, .pong:
            break
        }
    }

    private func appendTerminalOutput(_ payload: TerminalOutputPayload) {
        guard let decoded = Data(base64Encoded: payload.data),
              let chunk = String(data: decoded, encoding: .utf8) else { return }
        terminalText[payload.sessionId, default: ""] += stripANSI(chunk)
    }

    private func stripANSI(_ text: String) -> String {
        text.replacingOccurrences(
            of: "\u{001B}\\[[0-9;?]*[ -/]*[@-~]",
            with: "",
            options: .regularExpression
        )
    }
}
