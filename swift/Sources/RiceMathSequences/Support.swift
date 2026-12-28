import CRiceMathSequences

typealias Detail = RmSequencesErrorDetail

func check(_ code: Int32, _ detail: Detail) throws {
    if code != 0 { throw SequencesError(code: code, detail: detail) }
}

/// Calls a C function that writes one number.
func scalar<T: FixedWidthInteger>(
    _ body: (UnsafeMutablePointer<T>, UnsafeMutablePointer<Detail>) -> Int32
) throws -> T {
    var out: T = 0
    var detail = Detail()
    let code = body(&out, &detail)
    try check(code, detail)
    return out
}

/// An array with at least one element, so that its address is valid.
func padded<T>(_ a: [T], _ zero: T) -> [T] { a.isEmpty ? [zero] : a }

/// A zeroed array with at least one element.
func buffer<T>(_ count: Int, _ zero: T) -> [T] { [T](repeating: zero, count: max(count, 1)) }

func invalidLength(_ name: String) -> SequencesError {
    var d = Detail()
    d.code = 1
    withUnsafeMutableBytes(of: &d.field) { raw in
        for (i, b) in name.utf8.prefix(31).enumerated() { raw[i] = b }
    }
    return SequencesError(code: 1, detail: d)
}

func length(_ n: Int, _ name: String) throws -> Int {
    if n < 0 { throw invalidLength(name) }
    return n
}

func opaque<T>(_ p: UnsafeMutablePointer<T>) -> OpaquePointer { OpaquePointer(p) }
func opaque<T>(_ p: UnsafePointer<T>) -> OpaquePointer { OpaquePointer(p) }
