import { errorResponse, response } from "@/server/http";
import { expireDueInterviews, requireExpirySecret } from "@/server/interviews";

export const runtime = "nodejs";
export async function POST(request: Request) {
  try {
    requireExpirySecret(request);
    return response(await expireDueInterviews());
  } catch (error) { return errorResponse(error); }
}
