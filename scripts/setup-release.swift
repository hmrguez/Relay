// Run from Terminal on the signing Mac. No secrets go through the clipboard,
// temporary files, command arguments, or stdout.
import Foundation
import Security

func stop(_ message: String) -> Never {
    FileHandle.standardError.write(Data("\(message)\n".utf8))
    exit(1)
}

func check(_ status: OSStatus, _ operation: String) {
    guard status == errSecSuccess else {
        let detail = SecCopyErrorMessageString(status, nil) as String? ?? String(status)
        stop("\(operation) failed. \(detail)")
    }
}

func signingIdentity() -> (SecIdentity, String) {
    let query: [CFString: Any] = [
        kSecClass: kSecClassIdentity, kSecMatchLimit: kSecMatchLimitAll,
        kSecReturnRef: true, kSecMatchValidOnDate: Date()
    ]
    var items: CFTypeRef?
    check(SecItemCopyMatching(query as CFDictionary, &items), "Finding signing identities")
    let matches = (items as? [SecIdentity] ?? []).compactMap { identity -> (SecIdentity, String)? in
        var certificate: SecCertificate?
        guard SecIdentityCopyCertificate(identity, &certificate) == errSecSuccess,
              let certificate, let name = SecCertificateCopySubjectSummary(certificate) as String?,
              name.hasPrefix("Developer ID Application: ") else { return nil }
        return (identity, name)
    }
    guard !matches.isEmpty else { stop("Install a Developer ID Application identity in Keychain first.") }
    for (index, match) in matches.enumerated() { print("\(index + 1). \(match.1)") }
    if matches.count == 1 { return matches[0] }
    print("Which identity number should sign Relay?")
    guard let index = Int(readLine() ?? ""), (1...matches.count).contains(index) else { stop("Invalid identity.") }
    return matches[index - 1]
}

func exportIdentity(_ identity: SecIdentity, password: String) -> Data {
    var params = SecItemImportExportKeyParameters()
    params.version = UInt32(SEC_KEY_IMPORT_EXPORT_PARAMS_VERSION)
    var data: CFData?
    let phrase = password as CFString
    let status = withExtendedLifetime(phrase) {
        params.passphrase = Unmanaged.passUnretained(phrase)
        return SecItemExport(identity, .formatPKCS12, [], &params, &data)
    }
    check(status, "Exporting the selected identity")
    guard let data else { stop("Empty identity export.") }
    return data as Data
}

let (identity, name) = signingIdentity()
let team = String(name.suffix(11).prefix(10))
guard name.hasSuffix("(\(team))") else { stop("Cannot determine the Apple team.") }
print("This will send the selected signing identity and notarization credentials to hmrguez/Relay as RELAY_RELEASE.")
print("Apple Account email for team \(team) (Return to cancel)")
guard let email = readLine(), email.contains("@") else { stop("Cancelled.") }
var buffer = [CChar](repeating: 0, count: 256)
guard readpassphrase("Apple app-specific password: ", &buffer, buffer.count, RPP_REQUIRE_TTY) != nil,
      buffer[0] != 0 else { stop("An app-specific password is required.") }
let password = buffer.withUnsafeBufferPointer { String(cString: $0.baseAddress!) }
let phrase = UUID().uuidString
let payload = [
    "appleID": email, "password": password, "team": team, "p12Password": phrase,
    "p12": exportIdentity(identity, password: phrase).base64EncodedString()
]
let secret = try JSONEncoder().encode(payload).base64EncodedData()
guard secret.count < 48 * 1024 else { stop("Secret exceeds GitHub's size limit.") }

let pipe = Pipe()
let gh = Process()
gh.executableURL = URL(fileURLWithPath: "/usr/bin/env")
gh.arguments = ["gh", "secret", "set", "RELAY_RELEASE", "--repo", "hmrguez/Relay"]
gh.standardInput = pipe
try gh.run()
try pipe.fileHandleForWriting.write(contentsOf: secret)
try pipe.fileHandleForWriting.close()
gh.waitUntilExit()
guard gh.terminationStatus == 0 else { stop("Could not save RELAY_RELEASE. Check gh auth status.") }
print("Saved RELAY_RELEASE for hmrguez/Relay.")
