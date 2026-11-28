import { authenticatedUser } from "@/server/auth";
import { errorResponse, readJson, requireOrigin, response } from "@/server/http";
import { submitInterview } from "@/server/interviews";

export const runtime = "nodejs";
export async function POST(request: Request, { params }: { params: Promise<{ id: string }> }) {
  try {
    requireOrigin(request);
    const owner = await authenticatedUser();
    return response({ interview: await submitInterview(owner, (await params).id, await readJson(request)) });
  } catch (error) { return errorResponse(error); }
}
