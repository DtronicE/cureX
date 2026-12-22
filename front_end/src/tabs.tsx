import { createContext, useContext, type ReactNode } from 'react';
const Ctx = createContext({ value: '', set: (_: string) => {} });
type P = { children: ReactNode; className?: string; 'aria-label'?: string };
export function Tabs({ value, onValueChange, children }: P & { value: string; onValueChange: (v: string) => void }) {
  return <Ctx.Provider value={{ value, set: onValueChange }}><div>{children}</div></Ctx.Provider>;
}
export function TabsList({ children, ...p }: P) { return <div role="group" {...p}>{children}</div>; }
export function TabsTrigger({ value, children }: P & { value: string }) {
  const c = useContext(Ctx);
  return <button type="button" aria-pressed={c.value === value} onClick={() => c.set(value)}>{children}</button>;
}
export function TabsContent({ value, children, className }: P & { value: string }) {
  return useContext(Ctx).value === value ? <div className={className}>{children}</div> : null;
}
