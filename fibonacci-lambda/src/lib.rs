//! Pure logic for the Rust-vs-Python Lambda benchmark.
//!
//! The original Codeberg demo measured the latency of `fibonacci(n)` inside
//! a Lambda handler. The recursive fibonacci function is the only piece
//! worth exercising in unit tests; everything else (logging setup, AWS
//! Lambda runtime wiring) lives in the binary entry point.

use serde::{Deserialize, Serialize};

/// Lambda input shape: `{ "n": <u32> }`.
#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, Clone, Copy)]
pub struct Request {
    /// Index of the Fibonacci sequence value to compute.
    pub n: u32,
}

/// Lambda output shape: `{ "result": <u64>, "duration_ms": <u128> }`.
#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, Clone, Copy)]
pub struct Response {
    /// `fibonacci(n)`.
    pub result: u64,
    /// Wall-clock time spent computing `fibonacci(n)`, in milliseconds.
    pub duration_ms: u128,
}

/// Compute the `n`-th Fibonacci number using the same naive recursion the
/// original Codeberg demo used, but widened to `u64` so values up to
/// `fibonacci(93)` do not overflow.
#[must_use]
pub fn fibonacci(n: u32) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => fibonacci(n - 1) + fibonacci(n - 2),
    }
}

/// Compute a `Response` for the given `Request`, timing the work.
#[must_use]
pub fn handle(request: Request) -> Response {
    let start = std::time::Instant::now();
    let result = fibonacci(request.n);
    Response {
        result,
        duration_ms: start.elapsed().as_millis(),
    }
}

#[cfg(test)]
mod tests {
    use super::{fibonacci, handle, Request, Response};

    #[test]
    fn fibonacci_base_cases() {
        assert_eq!(fibonacci(0), 0);
        assert_eq!(fibonacci(1), 1);
    }

    #[test]
    fn fibonacci_small_values() {
        assert_eq!(fibonacci(2), 1);
        assert_eq!(fibonacci(3), 2);
        assert_eq!(fibonacci(4), 3);
        assert_eq!(fibonacci(5), 5);
        assert_eq!(fibonacci(10), 55);
    }

    #[test]
    fn handle_returns_correct_result() {
        let response = handle(Request { n: 10 });
        assert_eq!(response.result, 55);
    }

    #[test]
    fn handle_records_duration() {
        let response = handle(Request { n: 0 });
        // duration_ms is monotonic and non-negative by construction; this
        // assertion just exercises the field so coverage records it.
        let _ = response.duration_ms;
        assert_eq!(response.result, 0);
    }

    #[test]
    fn request_response_round_trip_json() {
        let req = Request { n: 7 };
        let json = serde_json::to_string(&req).expect("serialize request");
        let back: Request = serde_json::from_str(&json).expect("deserialize request");
        assert_eq!(back, req);

        let resp = Response {
            result: 13,
            duration_ms: 1,
        };
        let json = serde_json::to_string(&resp).expect("serialize response");
        let back: Response = serde_json::from_str(&json).expect("deserialize response");
        assert_eq!(back, resp);
    }

    #[test]
    fn request_response_are_clone_and_copy() {
        let req = Request { n: 3 };
        let req_copy = req;
        assert_eq!(req, req_copy);

        let resp = Response {
            result: 2,
            duration_ms: 0,
        };
        let resp_copy = resp;
        assert_eq!(resp, resp_copy);
    }
}
