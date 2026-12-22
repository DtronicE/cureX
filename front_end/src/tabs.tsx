import { createContext, useContext, useId, type ReactNode } from 'react';

type TabsContextValue = {
  value: string;
  set: (v: string) => void;
  idBase: string;
};

const Ctx = createContext<TabsContextValue>({ value: '', set: () => {}, idBase: 'tabs' });

type BaseProps = {
  children: ReactNode;
  className?: string;
  'aria-label'?: string;
};

export function Tabs({
  value,
  onValueChange,
  children,
}: {
  value: string;
  onValueChange: (v: string) => void;
  children: ReactNode;
}) {
  const idBase = useId();
  return (
    <Ctx.Provider value={{ value, set: onValueChange, idBase }}>
      <div>{children}</div>
    </Ctx.Provider>
  );
}

export function TabsList({ children, className, 'aria-label': label }: BaseProps) {
  return (
    <div role="tablist" aria-label={label} className={className}>
      {children}
    </div>
  );
}

export function TabsTrigger({ value, children, className }: BaseProps & { value: string }) {
  const { value: active, set, idBase } = useContext(Ctx);
  const selected = active === value;
  return (
    <button
      type="button"
      role="tab"
      id={`${idBase}-tab-${value}`}
      aria-selected={selected}
      aria-controls={`${idBase}-panel-${value}`}
      tabIndex={selected ? 0 : -1}
      className={className}
      data-state={selected ? 'active' : 'inactive'}
      onClick={() => set(value)}
    >
      {children}
    </button>
  );
}

export function TabsContent({ value, children, className }: BaseProps & { value: string }) {
  const { value: active, idBase } = useContext(Ctx);
  if (active !== value) return null;
  return (
    <div
      role="tabpanel"
      id={`${idBase}-panel-${value}`}
      aria-labelledby={`${idBase}-tab-${value}`}
      className={`tab-panel-enter ${className ?? ''}`.trim()}
    >
      {children}
    </div>
  );
}
