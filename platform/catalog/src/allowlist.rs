// Public curriculum files reviewed for browser export. Anything not listed here,
// including journals, solutions, local files and future additions, stays private.
pub const WORKSPACES: &[(&str, &[&str])] = &[
    ("fundamentals/01-variables-and-mutability", &[]),
    ("fundamentals/02-primitive-data-types", &[]),
    ("fundamentals/03-functions", &[]),
    ("fundamentals/04-control-flow", &[]),
    ("fundamentals/05-ownership", &[]),
    ("fundamentals/06-borrowing", &[]),
    ("fundamentals/07-references", &[]),
    ("fundamentals/08-slices", &[]),
    ("fundamentals/09-structs", &[]),
    ("fundamentals/10-enums", &[]),
    ("fundamentals/11-pattern-matching", &[]),
    ("fundamentals/12-collections", &[]),
    ("fundamentals/13-strings", &["fixtures/station.txt"]),
    ("fundamentals/14-error-handling", &[]),
    (
        "fundamentals/15-modules",
        &["src/pricing.rs", "src/receipt.rs"],
    ),
    (
        "beginner/01-calculator",
        &["src/arithmetic.rs", "src/expression.rs"],
    ),
    (
        "beginner/02-temperature-converter",
        &["src/reading.rs", "src/scale.rs"],
    ),
    (
        "beginner/03-todo-cli",
        &["src/ledger.rs", "src/snapshot.rs", "fixtures/archive.tsv"],
    ),
    (
        "beginner/04-word-counter",
        &["src/report.rs", "src/token.rs", "fixtures/newsletter.txt"],
    ),
    (
        "beginner/05-expense-tracker",
        &["src/ledger.rs", "src/money.rs", "fixtures/ledger.csv"],
    ),
    (
        "beginner/06-file-reader",
        &["src/reader.rs", "src/request.rs", "fixtures/dispatch.txt"],
    ),
    (
        "beginner/07-password-validator",
        &["src/policy.rs", "src/review.rs"],
    ),
    (
        "beginner/08-student-record-manager",
        &["src/roster.rs", "src/student.rs"],
    ),
    (
        "intermediate/01-json-parser",
        &["src/parser.rs", "src/tokens.rs", "fixtures/config.json"],
    ),
    (
        "intermediate/02-mini-shell",
        &["src/lexer.rs", "src/pipeline.rs"],
    ),
    (
        "intermediate/03-url-shortener",
        &["src/code.rs", "src/registry.rs"],
    ),
    (
        "intermediate/04-http-client",
        &["src/request.rs", "src/response.rs"],
    ),
    (
        "intermediate/05-in-memory-cache",
        &["src/cache.rs", "src/recency.rs"],
    ),
    (
        "intermediate/06-log-analyzer",
        &["src/record.rs", "src/summary.rs", "fixtures/incident.log"],
    ),
    (
        "intermediate/07-task-scheduler",
        &["src/ready.rs", "src/schedule.rs"],
    ),
    (
        "intermediate/08-simple-database",
        &[
            "src/database.rs",
            "src/journal.rs",
            "fixtures/deployments.jsonl",
        ],
    ),
    (
        "advanced/01-multithreaded-server",
        &["src/http.rs", "src/pool.rs"],
    ),
    (
        "advanced/02-async-job-queue",
        &["src/queue.rs", "src/worker.rs"],
    ),
    (
        "advanced/03-database-engine",
        &["src/history.rs", "src/transaction.rs"],
    ),
    (
        "advanced/04-distributed-cache",
        &["src/cluster.rs", "src/replica.rs"],
    ),
    (
        "advanced/05-file-system-watcher",
        &["src/changes.rs", "src/snapshot.rs"],
    ),
    (
        "advanced/06-message-broker",
        &["src/broker.rs", "src/delivery.rs"],
    ),
    (
        "advanced/07-concurrent-web-crawler",
        &["src/crawl.rs", "src/pages.rs", "fixtures/site.txt"],
    ),
    (
        "advanced/08-rate-limiting-service",
        &["src/limiter.rs", "src/window.rs"],
    ),
    (
        "advanced/09-event-projection",
        &["src/model.rs", "src/projection.rs", "fixtures/events.txt"],
    ),
    (
        "advanced/10-lease-registry",
        &["src/clock.rs", "src/registry.rs", "fixtures/timeline.txt"],
    ),
    ("expert/01-memory-pool", &["src/pool.rs", "src/slot.rs"]),
    (
        "expert/02-custom-allocator",
        &["src/arena.rs", "src/free.rs"],
    ),
    (
        "expert/03-lock-free-queue",
        &["src/endpoints.rs", "src/ring.rs"],
    ),
    (
        "expert/04-mini-runtime",
        &["src/executor.rs", "src/signal.rs"],
    ),
    (
        "expert/05-high-performance-proxy",
        &["src/dispatch.rs", "src/route.rs"],
    ),
    (
        "bug-hunting/01-fragmented-frames",
        &["src/frame.rs", "src/stream.rs", "fixtures/sample.txt"],
    ),
    (
        "bug-hunting/02-lock-order",
        &["src/account.rs", "src/transfer.rs"],
    ),
    (
        "bug-hunting/03-allocation-budget",
        &["src/report.rs", "src/sample.rs", "fixtures/events.txt"],
    ),
    (
        "bug-hunting/04-compiler-errors",
        &["src/entry.rs", "src/output.rs"],
    ),
    (
        "bug-hunting/05-ownership-bugs",
        &["src/envelope.rs", "src/handoff.rs"],
    ),
    (
        "bug-hunting/06-lifetime-bugs",
        &["src/lookup.rs", "src/record.rs"],
    ),
    (
        "bug-hunting/07-async-bugs",
        &["src/spool.rs", "src/wire.rs"],
    ),
    (
        "bug-hunting/08-memory-bugs",
        &["src/compact.rs", "src/raw.rs"],
    ),
];

pub const COMMON_FILES: &[&str] = &[
    "Cargo.toml",
    "src/main.rs",
    "src/lib.rs",
    "tests/integration_tests.rs",
];
