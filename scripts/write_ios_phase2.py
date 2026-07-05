from pathlib import Path

ROOT = Path("/Volumes/Seagate/developer/personal/relay/apps/ios/Relay")

files = {
"RelayApp.swift": '''import SwiftUI

@main
struct RelayApp: App {
    @State private var connection = RelayConnection()

    var body: some Scene {
        WindowGroup {
            ContentView()
                .environment(connection)
                .preferredColorScheme(.dark)
        }
    }
}
''',
"ContentView.swift": '''import SwiftUI

struct ContentView: View {
    @Environment(RelayConnection.self) private var connection

    var body: some View {
        TabView {
            SessionsListView()
                .tabItem { Label("Sessions", systemImage: "terminal") }
            SettingsView()
                .tabItem { Label("Settings", systemImage: "gear") }
        }
        .task {
            if connection.isConfigured {
                await connection.connectIfNeeded()
            }
        }
    }
}
''',
}

for name, content in files.items():
    p = ROOT / name
    p.write_text(content)
    print("wrote", name)
