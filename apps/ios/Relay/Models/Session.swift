import Foundation

struct SessionSummary: Codable, Identifiable, Hashable {
    let id: UUID
    let name: String
    let kind: SessionKind
    let state: SessionState
    let cwd: String?
    let createdAt: Date

    enum CodingKeys: String, CodingKey {
        case id, name, kind, state, cwd
        case createdAt = "created_at"
    }
}

enum SessionKind: String, Codable { case shell, tmux, agent }
enum SessionState: String, Codable { case starting, running, detached, exited }

enum ConnectionState: Equatable {
    case disconnected, connecting, connected
    case failed(String)
}
