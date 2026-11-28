import "server-only";
import { Pool } from "pg";
import { ApiError } from "./http";
import { databaseConfig } from "./database-config";

let pool: Pool | undefined;
export function database() {
  const connectionString = process.env.DATABASE_URL;
  if (!connectionString) throw new ApiError(503, "configuration_error", "Service is not configured.");
  if (!pool) {
    try {
      pool = new Pool(databaseConfig(connectionString, process.env.DATABASE_CA_CERT));
    } catch {
      throw new ApiError(503, "configuration_error", "Database connection must use verified TLS.");
    }
  }
  return pool;
}
