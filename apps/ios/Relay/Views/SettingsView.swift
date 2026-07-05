import SwiftUI

struct SettingsView: View {
    @Environment(RelayConnection.self) private var connection
    @State private var draft = AppSettings.defaults

    var body: some View {
        NavigationStack {
            Form {
                Section("Mac Daemon") {
                    TextField("Host", text: $draft.host)
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                    TextField("Port", value: $draft.port, format: .number)
                        .keyboardType(.numberPad)
                    SecureField("Token", text: $draft.token)
                }
                Section {
                    Text("Simulator: 127.0.0.1. Device: your Mac LAN IP.")
                        .font(.footnote).foregroundStyle(.secondary)
                }
                Section {
                    Button("Save & Connect") {
                        connection.settings = draft
                        connection.saveSettings()
                        Task {
                            connection.disconnect()
                            await connection.reconnect()
                            await connection.refreshSessions()
                        }
                    }
                    Button("Disconnect", role: .destructive) { connection.disconnect() }
                }
                if let error = connection.lastError {
                    Section("Error") { Text(error).foregroundStyle(.red).font(.footnote) }
                }
            }
            .navigationTitle("Settings")
            .onAppear { draft = connection.settings }
        }
    }
}
