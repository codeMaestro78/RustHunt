import type { MetadataRoute } from "next";
import { getCatalog } from "@/lib/catalog";
import { publicOrigin } from "@/lib/public-origin";

export default function sitemap(): MetadataRoute.Sitemap {
  return ["/", "/learn", "/challenges", ...getCatalog().map(({ id }) => `/challenges/${id}`)]
    .map((path) => ({ url: `${publicOrigin}${path}` }));
}
