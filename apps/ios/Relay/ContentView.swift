import SwiftUI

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
