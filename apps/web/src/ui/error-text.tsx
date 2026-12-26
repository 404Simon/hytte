export function ErrorText({ children }: { children: string | undefined }) {
  if (children === undefined) return null;
  return (
    <p role="alert" className="font-semibold text-danger">
      {children}
    </p>
  );
}
