import SwiftUI

struct SessionsListView: View {
    @Environment(RelayConnection.self) private var connection

    var body: some View {
        NavigationStack {
            List {
                Section { ConnectionBanner(state: connection.connectionState) }
                Section("Sessions") {
                    if connection.sessions.isEmpty {
                        ContentUnavailableView("No sessions", systemImage: "terminal")
                    } else {
                        ForEach(connection.sessions) { session in
                            NavigationLink(value: session) {
                                VStack(alignment: .leading) {
                                    Text(session.name).font(.headline)
                                    Text(session.state.rawValue).font(.caption).foregroundStyle(.secondary)
                                }
                            }
                        }
                    }
                }
            }
            .navigationTitle("Relay")
            .navigationDestination(for: SessionSummary.self) { session in
                TerminalView(session: session)
            }
            .toolbar {
                ToolbarItemGroup(placement: .topBarTrailing) {
                    Button { Task { await connection.refreshSessions() } } label: {
                        Image(systemName: "arrow.clockwise")
                    }
                    Button("New") { Task { await connection.createSession(name: "dev") } }
                }
            }
            .refreshable {
                await connection.connectIfNeeded()
                await connection.refreshSessions()
            }
            .task {
                await connection.connectIfNeeded()
                await connection.refreshSessions()
            }
        }
    }
}

private struct ConnectionBanner: View {
    let state: ConnectionState
    var body: some View {
        HStack {
            Circle().fill(color).frame(width: 8, height: 8)
            Text(label).font(.subheadline)
            Spacer()
        }
    }
    private var label: String {
        switch state {
        case .disconnected: return "Disconnected"
        case .connecting: return "Connecting…"
        case .connected: return "Connected"
        case let .failed(m): return "Failed: \(m)"
        }
    }
    private var color: Color {
        switch state {
        case .connected: return .green
        case .connecting: return .yellow
        case .failed: return .red
        case .disconnected: return .gray
        }
    }
}
