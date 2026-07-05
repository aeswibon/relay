import Foundation

struct Envelope<C: Codable>: Codable {
    var v: Int
    var seq: Int64
    var ts: Int64
    var msg: C
}

struct TerminalInputPayload: Codable {
    let sessionId: UUID
    let data: String
    enum CodingKeys: String, CodingKey { case sessionId = "session_id", data }
}

struct TerminalOutputPayload: Codable {
    let sessionId: UUID
    let data: String
    enum CodingKeys: String, CodingKey { case sessionId = "session_id", data }
}

enum ClientMessage: Encodable {
    case listSessions
    case createSession(name: String, command: String?)
    case attachSession(sessionId: UUID)
    case terminalInput(TerminalInputPayload)
    case ping

    private enum CodingKeys: String, CodingKey {
        case type, name, command, sessionId = "session_id", data
    }

    func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        switch self {
        case .listSessions:
            try c.encode("list_sessions", forKey: .type)
        case let .createSession(name, command):
            try c.encode("create_session", forKey: .type)
            try c.encode(name, forKey: .name)
            try c.encodeIfPresent(command, forKey: .command)
        case let .attachSession(sessionId):
            try c.encode("attach_session", forKey: .type)
            try c.encode(sessionId, forKey: .sessionId)
        case let .terminalInput(payload):
            try c.encode("terminal_input", forKey: .type)
            try c.encode(payload.sessionId, forKey: .sessionId)
            try c.encode(payload.data, forKey: .data)
        case .ping:
            try c.encode("ping", forKey: .type)
        }
    }
}

enum DaemonMessage {
    case hello(daemonVersion: String, protocolVersion: String)
    case sessionList(sessions: [SessionSummary])
    case sessionCreated(session: SessionSummary)
    case sessionExited(sessionId: UUID, exitCode: Int?)
    case terminalOutput(TerminalOutputPayload)
    case error(code: String, message: String)
    case pong
}

extension DaemonMessage: Decodable {
    private enum CodingKeys: String, CodingKey {
        case type, daemonVersion = "daemon_version", protocolVersion = "protocol"
        case sessions, session, sessionId = "session_id", exitCode = "exit_code"
        case data, code, message
    }

    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        switch try c.decode(String.self, forKey: .type) {
        case "hello":
            self = .hello(
                daemonVersion: try c.decode(String.self, forKey: .daemonVersion),
                protocolVersion: try c.decode(String.self, forKey: .protocolVersion)
            )
        case "session_list":
            self = .sessionList(sessions: try c.decode([SessionSummary].self, forKey: .sessions))
        case "session_created":
            self = .sessionCreated(session: try c.decode(SessionSummary.self, forKey: .session))
        case "session_exited":
            self = .sessionExited(
                sessionId: try c.decode(UUID.self, forKey: .sessionId),
                exitCode: try c.decodeIfPresent(Int.self, forKey: .exitCode)
            )
        case "terminal_output":
            self = .terminalOutput(try TerminalOutputPayload(from: decoder))
        case "error":
            self = .error(code: try c.decode(String.self, forKey: .code), message: try c.decode(String.self, forKey: .message))
        case "pong":
            self = .pong
        default:
            throw DecodingError.dataCorruptedError(forKey: .type, in: c, debugDescription: "unknown type")
        }
    }
}
