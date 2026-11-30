const returnRoute = /^\/(?:progress|learn|challenges|saved\/[a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12}|(?:workspaces|challenges)\/[a-z0-9-]+\/[a-z0-9-]+)$/i;

export function signInReturn(value: string | null | undefined): string {
  return value && value.length <= 180 && !/\s/.test(value) && returnRoute.test(value) ? value : "/progress";
}

export function signInLink(path: string) {
  return `/sign-in?next=${encodeURIComponent(signInReturn(path))}`;
}
