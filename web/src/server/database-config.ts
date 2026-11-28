import type { PoolConfig } from "pg";

/** Construct connection options without letting URL SSL parameters override the CA. */
export function databaseConfig(connectionString: string, ca: string | undefined): PoolConfig {
  const url = new URL(connectionString);
  if (!["postgres:", "postgresql:"].includes(url.protocol) || !url.hostname ||
    url.searchParams.has("host") || url.searchParams.getAll("sslmode").length > 1 ||
    (!["localhost", "127.0.0.1", "[::1]"].includes(url.hostname) &&
      url.searchParams.get("sslmode") !== "verify-full")) throw new Error("Invalid database TLS configuration");

  const config: PoolConfig = { connectionString, max: 3, connectionTimeoutMillis: 10000, idleTimeoutMillis: 60000 };
  if (ca !== undefined) {
    if (!ca.trim() || url.searchParams.has("sslcert") || url.searchParams.has("sslkey")) {
      throw new Error("Invalid database CA configuration");
    }
    // pg parses SSL-related URL parameters after config.ssl and would replace it.
    for (const key of ["sslmode", "sslrootcert", "ssl"]) url.searchParams.delete(key);
    config.connectionString = url.toString();
    config.ssl = { ca, rejectUnauthorized: true };
  }
  return config;
}
