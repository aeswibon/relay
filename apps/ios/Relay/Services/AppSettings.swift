import Foundation

struct AppSettings: Codable, Equatable {
    var host: String
    var port: Int
    var token: String

    static let defaults = AppSettings(host: "127.0.0.1", port: 8765, token: "relay-dev")

    var webSocketURL: URL? {
        var c = URLComponents()
        c.scheme = "ws"
        c.host = host
        c.port = port
        c.path = "/ws"
        c.queryItems = [URLQueryItem(name: "token", value: token)]
        return c.url
    }
}
