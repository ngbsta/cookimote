// The empty app that shows whether an iPhone app of our own could be built on what is there: the screens and the core stay as they are, and only what a platform brings is here
// (docs/layers.md, shells/app.js). It belongs to the tests and to nothing that anybody installs.
import UIKit
import WebKit

@main final class Shell: UIResponder, UIApplicationDelegate {
    var window: UIWindow?
    func application(_ app: UIApplication, didFinishLaunchingWithOptions options: [UIApplication.LaunchOptionsKey: Any]?) -> Bool {
        window = UIWindow(frame: UIScreen.main.bounds)
        window?.rootViewController = Screen()
        window?.makeKeyAndVisible()
        return true
    }
}

final class Screen: UIViewController, WKURLSchemeHandler, WKScriptMessageHandler {
    // What the test says: where the introduction service is, and what the camera would have read.
    let said = ProcessInfo.processInfo.environment
    let kept = UserDefaults.standard
    var web: WKWebView!
    var lines: [Int: URLSessionWebSocketTask] = [:]

    override func viewDidLoad() {
        super.viewDidLoad()
        let c = WKWebViewConfiguration()
        c.setURLSchemeHandler(self, forURLScheme: "cookimote")
        c.userContentController.add(self, name: "app")
        web = WKWebView(frame: view.bounds, configuration: c)
        web.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        web.scrollView.contentInsetAdjustmentBehavior = .never
        web.isInspectable = true
        view.addSubview(web)
        web.load(URLRequest(url: URL(string: "cookimote://app/")!))
    }

    // ---- the address of the page ----
    func webView(_ w: WKWebView, start t: any WKURLSchemeTask) {
        let url = t.request.url!, script = url.path == "/kept.js"
        var body = Data()
        if script {
            let all = (kept.dictionary(forKey: "small") ?? [:]).compactMapValues { $0 as? String }.map { "\(text($0.key)):\($0.value)" }
            body = Data("window.KEPT = {\(all.joined(separator: ","))};".utf8)
        } else if url.path == "/" || url.path.isEmpty {
            body = try! Data(contentsOf: Bundle.main.url(forResource: "app", withExtension: "html")!)
        }
        let head = HTTPURLResponse(url: url, statusCode: body.isEmpty ? 404 : 200, httpVersion: "HTTP/1.1", headerFields: ["Content-Type": script ? "text/javascript" : "text/html; charset=utf-8"])!
        t.didReceive(head)
        t.didReceive(body)
        t.didFinish()
    }
    func webView(_ w: WKWebView, stop t: any WKURLSchemeTask) {}

    // ---- what the page asks for ----
    func userContentController(_ c: WKUserContentController, didReceive m: WKScriptMessage) {
        guard let s = m.body as? String, let v = try? JSONSerialization.jsonObject(with: Data(s.utf8)) as? [String: Any] else { return }
        let id = v["id"] as? Int ?? 0
        switch v["t"] as? String {
        case "open": open(id, v["path"] as? String ?? "")
        case "say": lines[id]?.send(.string(v["m"] as? String ?? "")) { _ in }
        case "close": lines.removeValue(forKey: id)?.cancel(with: .normalClosure, reason: nil)
        case "scan": tell(["t": "scan", "v": said["INVITE"] ?? ""])
        case "keep":
            var small = kept.dictionary(forKey: "small") ?? [:]
            small[v["k"] as? String ?? ""] = text(v["v"] ?? NSNull())
            kept.set(small, forKey: "small")
        case "tick": UIImpactFeedbackGenerator(style: .light).impactOccurred()
        case "awake": UIApplication.shared.isIdleTimerDisabled = v["v"] as? Bool ?? false
        case "note": note(v["v"] as? String ?? "")
        default: break
        }
    }
    func text(_ v: Any) -> String { (try? JSONSerialization.data(withJSONObject: v, options: .fragmentsAllowed)).map { String(decoding: $0, as: UTF8.self) } ?? "null" }
    func tell(_ v: [String: Any]) { DispatchQueue.main.async { self.web.evaluateJavaScript("fromApp(\(self.text(v)))") } }
    func note(_ s: String) {
        guard let u = URL(string: "http://127.0.0.1:2701/note?s=" + (s.addingPercentEncoding(withAllowedCharacters: .alphanumerics) ?? "")) else { return }
        URLSession.shared.dataTask(with: u).resume()
    }

    // ---- the line to the introduction service: no page stands behind it, so it says of none where it comes from ----
    func open(_ id: Int, _ path: String) {
        let w = URLSession.shared.webSocketTask(with: URL(string: (said["SERVICE"] ?? "") + path)!)
        lines[id] = w
        w.resume()
        w.sendPing { e in if e == nil { self.tell(["t": "line", "id": id, "do": "open"]) } }
        hear(id, w)
    }
    func hear(_ id: Int, _ w: URLSessionWebSocketTask) {
        w.receive { r in
            guard case .success(.string(let m)) = r else { return self.tell(["t": "line", "id": id, "do": "closed"]) }
            self.tell(["t": "line", "id": id, "do": "said", "m": m])
            self.hear(id, w)
        }
    }
}
