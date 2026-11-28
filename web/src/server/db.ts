import "server-only";
import { Pool } from "pg";
import { ApiError } from "./http";

let pool: Pool | undefined;
export function database() {
  const connectionString = process.env.DATABASE_URL;
  if (!connectionString) throw new ApiError(503, "configuration_error", "Service is not configured.");
  try {
    const url = new URL(connectionString);
    if (!["postgres:", "postgresql:"].includes(url.protocol) || !url.hostname ||
      url.searchParams.has("host") || url.searchParams.getAll("sslmode").length > 1 ||
      (!["localhost", "127.0.0.1", "[::1]"].includes(url.hostname) &&
        url.searchParams.get("sslmode") !== "verify-full")) throw new Error();
  } catch {
    throw new ApiError(503, "configuration_error", "Database connection must use verified TLS.");
  }
  if (!pool) pool = new Pool({ connectionString, max: 3, connectionTimeoutMillis: 10000, idleTimeoutMillis: 60000 });
  return pool;
}
