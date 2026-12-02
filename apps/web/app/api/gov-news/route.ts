import { constructionHeadlines } from "../../../lib/gov-news";

export async function GET() {
  try {
    const items = await constructionHeadlines();
    return Response.json({ ok: true, items });
  } catch {
    return Response.json({ ok: false, items: [] });
  }
}
