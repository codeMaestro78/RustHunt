import ReactMarkdown from "react-markdown";

export function ChallengeBrief({ markdown }: { markdown: string }) {
  return (
    <article className="challenge-brief">
      <ReactMarkdown skipHtml components={{
        h1: () => null,
        a: ({ children, href }) => href?.startsWith("https://")
          ? <a href={href}>{children}</a>
          : <>{children}</>,
      }}>
        {markdown}
      </ReactMarkdown>
    </article>
  );
}
