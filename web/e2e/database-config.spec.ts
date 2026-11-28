import { expect, test } from "@playwright/test";
import pg from "pg";
import { databaseConfig } from "../src/server/database-config";

const remote = "postgresql://app:password@db.example.test:5432/postgres?sslmode=verify-full&sslrootcert=%2Fhome%2Fuser%2Fca.crt";

test("configured CA reaches pg without URL settings overriding TLS", () => {
  const ca = "test certificate contents";
  const config = databaseConfig(remote, ca);
  const client = new pg.Client(config);
  expect((client as unknown as { connectionParameters: { ssl: unknown } }).connectionParameters.ssl).toEqual({ ca, rejectUnauthorized: true });
  expect(new URL(config.connectionString!).searchParams.has("sslrootcert")).toBe(false);
  expect(new URL(config.connectionString!).searchParams.has("sslmode")).toBe(false);
});

test("rejects insecure remote connections and empty or conflicting CA settings", () => {
  expect(() => databaseConfig(remote.replace("verify-full", "require"), "ca")).toThrow();
  expect(() => databaseConfig(remote, "  ")).toThrow();
  expect(() => databaseConfig(`${remote}&sslkey=client.key`, "ca")).toThrow();
});

test("preserves existing local and system CA connections without an added CA", () => {
  const local = "postgresql://app@localhost/postgres";
  expect(databaseConfig(local, undefined).connectionString).toBe(local);
  const system = "postgresql://app@db.example.test/postgres?sslmode=verify-full";
  expect(databaseConfig(system, undefined).connectionString).toBe(system);
});
