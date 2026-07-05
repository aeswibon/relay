import SwiftUI

struct TerminalView: View {
    @Environment(RelayConnection.self) private var connection
    let session: SessionSummary
    @State private var input = ""

    var body: some View {
        VStack(spacing: 0) {
            ScrollView {
                Text(connection.terminalText[session.id, default: ""])
                    .font(.system(.body, design: .monospaced))
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .padding()
            }
            Divider()
            HStack {
                TextField("Command", text: $input)
                    .textFieldStyle(.roundedBorder)
                    .font(.system(.body, design: .monospaced))
                    .submitLabel(.send)
                    .onSubmit(send)
                Button("Send", action: send).buttonStyle(.borderedProminent)
            }
            .padding()
        }
        .navigationTitle(session.name)
        .navigationBarTitleDisplayMode(.inline)
        .task { await connection.openSession(session) }
    }

    private func send() {
        let cmd = input
        guard !cmd.isEmpty else { return }
        input = ""
        Task { await connection.sendInput(cmd, to: session.id) }
    }
}
