import { authenticatedUser } from "@/server/auth";
import { errorResponse, readJson, requireOrigin, response } from "@/server/http";
import { prepareInterview } from "@/server/interviews";

export const runtime = "nodejs";
export async function POST(request: Request) {
  try {
    requireOrigin(request);
    const owner = await authenticatedUser();
    return response(await prepareInterview(owner, await readJson(request)), 201);
  } catch (error) { return errorResponse(error); }
}
