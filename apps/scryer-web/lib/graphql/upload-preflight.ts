/**
 * The server refuses a multipart request without this header. A browser sends
 * it to another origin only after asking that origin, so a page elsewhere
 * cannot post an upload with the user's cookies.
 */
export const UPLOAD_PREFLIGHT_HEADERS = {
  "x-graphql-turbo-preflight": "1",
} as const;
