import { useEffect, useState, type ReactNode } from 'react';
import { ArrowDown, ArrowRight, Check, Copy, Terminal, ShieldCheck, Layers, Fingerprint, Moon, Sun, ArrowUpRight, Folder, Command, Mail, Github, MessageCircle } from 'lucide-react';
import { Tabs, TabsList, TabsTrigger, TabsContent } from '@/components/ui/tabs';

function CopyButton({ text, label = 'Copy build command' }: { text: string; label?: string }) {
  const [status, setStatus] = useState<'ready' | 'copied' | 'failed'>('ready');
  return <button className="copy-button" aria-label={status === 'copied' ? 'Copied to clipboard' : label} onClick={async () => {
    try { await navigator.clipboard.writeText(text); setStatus('copied'); } catch { setStatus('failed'); }
  }}>{status === 'copied' ? <Check size={16} /> : <Copy size={16} />}<span className="sr-only" role="status">{status === 'copied' ? 'Copied to clipboard' : status === 'failed' ? 'Copy unavailable. Select the command to copy it manually.' : ''}</span></button>;
}
function Chapter({ number, title, intro, children, id }: { number: string; title: string; intro: string; children: ReactNode; id: string }) {
  return <section className="chapter" id={id}><div className="chapter-heading"><span className="chapter-number">{number}</span><div><h2>{title}</h2><p>{intro}</p></div><a href={`#${id}`} className="section-link" aria-label={`Link to ${title}`}>↗</a></div>{children}</section>;
}
const benchmarks = [
  ['Initial copy', 'cold', '1.38–1.47 s', '1 GiB'],
  ['No changes', 'warm', '0.51–0.52 s', '0'],
  ['No changes', 'cold', '1.14–1.21 s', '0'],
  ['8 bytes changed', 'warm', '1.52–2.13 s', '1 MiB'],
  ['1 more byte changed', 'cold', '2.09–2.35 s', '1 MiB'],
];
const limits = [
  ['Fixed-size, not rolling', 'Inserting bytes near the start changes every later chunk, unlike rsync’s rolling checksum.'],
  ['Local or mounted directories', 'No network protocol. Both sides are read and hashed on every run.'],
  ['Not a metadata mirror', 'Empty directories and extended attributes are not guaranteed to be preserved. Permission or timestamp changes alone are not propagated.'],
  ['Keep the source still', 'Do not edit source files during a sync. Truncation of a mapped file can crash the process.'],
  ['File-to-folder changes', 'If a file becomes a folder of the same name, remove the old destination file by hand.'],
  ['Interrupted syncs', 'A killed process can leave .curex-tmp-* files. These are safe to delete.'],
];
export default function Curex() {
  const [output, setOutput] = useState('cli');
  const [os, setOs] = useState('linux');
  const outputMode = output === 'json' ? 'json' : 'cli';
  const platform = os === 'macos' || os === 'windows' ? os : 'linux';
  const [theme, setTheme] = useState(() => document.documentElement.dataset['theme'] ?? 'dark');
  const mounted = true;
  useEffect(() => {
    document.documentElement.dataset['theme'] = theme;
    try { localStorage.setItem('curex-theme', theme); } catch { /* storage blocked */ }
  }, [theme]);
  useEffect(() => {
    if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    const observer = new IntersectionObserver((entries) => {
      entries.forEach((entry) => {
        if (entry.isIntersecting) { entry.target.classList.add('is-revealed'); observer.unobserve(entry.target); }
      });
    }, { threshold: 0.08 });
    document.querySelectorAll('.chapter, .quickstart, .about').forEach((section) => observer.observe(section));
    return () => observer.disconnect();
  }, []);
  const bin = platform === 'windows' ? '.\\target\\release\\curex.exe' : './target/release/curex';
  const dir = platform === 'windows' ? '.\\' : './';
  const quickCommand = `cargo build --release --locked\n${platform === 'windows' ? 'New-Item -ItemType Directory -Force media' : 'mkdir -p media'}`;
  const runCommand = [`init ${dir}backup`, `sync ${dir}media ${dir}backup --dry-run`, `sync ${dir}media ${dir}backup --json`, `verify ${dir}media ${dir}backup`].map((c) => `${bin} ${c}`).join('\n');
  return <>
    <a className="skip-link" href="#main">Skip to content</a>
    <header className="topbar"><div className="topbar-inner"><a href="#" className="wordmark" aria-label="cureX home">cure<span>X</span><span className="version">v0.1.0</span></a><nav aria-label="Main navigation"><a href="#how-it-works">The field guide</a><a href="#benchmarks">Benchmarks</a><a href="#about">Contact</a><a href="#quickstart" className="nav-start">Get started <ArrowUpRight size={14} /></a></nav></div></header>
    <main id="main" className="page-shell">
      <section className="hero">
        <div className="hero-copy"><div className="eyebrow"><span className="status-dot" /> A RUST COMMAND-LINE BACKUP TOOL</div><h1>Change less.<br />Verify <span>everything.</span></h1><p className="hero-description">Sync one directory into another. Copy only the chunks that changed. Check every file before replacing it.</p><div className="hero-actions"><a className="primary-button" href="#quickstart">Build from source <ArrowRight size={17} /></a><a className="text-button" href="#how-it-works">Read the field guide <ArrowDown size={15} /></a></div><div className="build-command"><span className="prompt-symbol">$</span><code>cargo build --release --locked</code><CopyButton text="cargo build --release --locked" /></div><p className="command-note">Rust 1.89+ <span>·</span> No prebuilt releases published yet.</p></div>
        <div className="preview-wrap"><div className="terminal-card"><div className="terminal-top"><div className="terminal-label"><Terminal size={15} /><span>curex / preview</span></div><Tabs value={outputMode} onValueChange={setOutput}><TabsList aria-label="Preview output format" className="terminal-tabs"><TabsTrigger value="cli">CLI</TabsTrigger><TabsTrigger value="json">JSON</TabsTrigger></TabsList></Tabs></div><div className="terminal-body">{outputMode === 'cli' ? <><div className="terminal-comment"># Prepare the destination</div><pre><span>$</span> curex init ./backup</pre><div className="terminal-comment"># Preview without writing</div><pre><span>$</span> curex sync ./media ./backup --dry-run</pre><div className="terminal-comment"># Sync, then check integrity</div><pre><span>$</span> curex sync ./media ./backup --json<br /><span>$</span> curex verify ./media ./backup</pre></> : <><div className="terminal-comment"># Illustrative benchmark summary</div><pre className="json-code">{'{\n  "step": "8 bytes changed",\n  "cache": "warm",\n  "time": "1.52–2.13 s",\n  "bytes_transferred": "1 MiB",\n  "fallbacks": 0\n}'}</pre><div className="terminal-comment">Not a captured CLI response or output schema.</div></>}</div><div className="chunk-preview"><div className="chunk-heading"><span><Folder size={13} /> FIXED-SIZE CHUNKS</span><span>1 MiB default</span></div><div className="chunks" aria-label="Illustration of a single changed chunk among unchanged chunks">{Array.from({ length: 12 }, (_, i) => <div key={i} className={i === 7 ? 'chunk changed' : 'chunk'}>{i === 7 ? <ArrowDown size={15} /> : <span />}</div>)}</div><div className="chunk-legend"><span><i /> Unchanged</span><span><i className="changed-key" /> Changed → copied from source</span></div></div><div className="terminal-bottom"><ShieldCheck size={13} /><span>Hash-checked before replacement</span><span className="preview-tag">ILLUSTRATION</span></div></div><p className="preview-caption">A smaller change. A verified replacement.</p></div>
      </section>
      <div className="principles"><span><Layers size={17} /> Fixed-size chunks</span><span><Fingerprint size={17} /> BLAKE3 hashing</span><span><ShieldCheck size={17} /> Verified replacement</span><span><Terminal size={17} /> CLI + JSON output</span></div>
      <div className="guide-intro"><div className="eyebrow">THE FIELD GUIDE</div><p>No magic. Just the details.</p><span>FOUR CHAPTERS / ONE TOOL</span></div>
      <Chapter number="01" id="how-it-works" title="How it works" intro="A deliberate path from source to destination.">
        <div className="three-cards"><article className="info-card"><div className="card-top"><Layers size={19} /><span>01 / SPLIT</span></div><h3>Break it into chunks.</h3><p>Files are split into fixed-size chunks, 1 MiB by default. Each chunk gets a BLAKE3 hash.</p></article><article className="info-card"><div className="card-top"><Fingerprint size={19} /><span>02 / COMPARE</span></div><h3>Find what changed.</h3><p>Both directories are read and hashed on every run. Only changed source chunks are transferred.</p></article><article className="info-card"><div className="card-top"><ShieldCheck size={19} /><span>03 / VERIFY</span></div><h3>Check. Then replace.</h3><p>A temporary copy is patched and hash-checked before being renamed into place.</p></article></div>
        <div className="inline-note"><Command size={15} /><span>Three commands, one workflow.</span><code>init <ArrowRight size={12} /> sync <ArrowRight size={12} /> verify</code></div>
      </Chapter>
      <Chapter number="02" id="safety" title="Safety, by design." intro="The destination is protected. Destructive actions are explicit.">
        <div className="two-cards"><article className="info-card safety-card"><ShieldCheck size={21} /><div><h3>Prepare before you write.</h3><p>Sync only writes into a directory prepared with <code>init</code>. Nested source and destination directories are refused. Symlinks are neither followed nor copied.</p></div></article><article className="info-card safety-card"><Check size={21} /><div><h3>Deletion is your decision.</h3><p><code>--delete</code> is opt-in and removes only files cureX wrote earlier. Deletion is skipped if any file failed to sync.</p></div></article></div><div className="safety-strip"><span className="status-dot" /><p>Each file is built as a temporary copy, hash-checked, then renamed into place.</p><span>VERIFY FIRST.</span></div>
      </Chapter>
      <Chapter number="03" id="benchmarks" title="Measured. Not promised." intro="Real runs, with the context left in.">
        <div className="benchmark-panel"><div className="benchmark-context"><span className="small-label">TEST ENVIRONMENT</span><p>1 GiB random data · one file · two runs</p><span>Linux VM (kernel 6.18) / ext4 / Intel Xeon 2.10 GHz / 1 CPU thread / about 4 GB RAM</span></div><div className="table-scroll"><table><caption className="sr-only">Measured cureX benchmark results</caption><thead><tr><th>Step</th><th>Cache</th><th>Time</th><th>Bytes transferred</th></tr></thead><tbody>{benchmarks.map(([step, cache, time, bytes]) => <tr key={`${step}-${cache}`}><td>{step}</td><td><span className={`cache-tag ${cache}`}>{cache}</span></td><td className="mono">{time}</td><td className="mono transfer-value">{bytes}</td></tr>)}</tbody></table></div><div className="benchmark-caveats"><h3><span>↳</span> Read the trade-off, too.</h3><p>Updating a changed file took <strong>longer than the initial copy</strong> here. “Bytes transferred” counts changed source data, not disk writes. cureX first copies the old destination file (a full rewrite on ext4), patches it, then re-hashes it. Safety comes at the cost of speed.</p><p className="fine-print">Fallbacks: 0. “Cold” means best-effort page-cache eviction; the VM host may still have cached data. Multi-core speed-up was not measured. No comparison against rsync.</p></div></div>
      </Chapter>
      <Chapter number="04" id="limits" title="Know the boundaries." intro="What it supports. What it doesn’t promise.">
        <div className="os-panel"><div className="os-heading"><h3>OS support</h3><span className="small-label">REQUESTED COPY PATHS, NOT GUARANTEES</span></div><div className="table-scroll"><table><caption className="sr-only">cureX operating system support</caption><thead><tr><th>Operating system</th><th>Status</th><th>Copy path requested</th></tr></thead><tbody><tr><td>Linux</td><td><span className="support tested"><span /> Built and tested</span></td><td className="mono">copy_file_range / sendfile</td></tr><tr><td>macOS</td><td><span className="support">Not yet tested</span></td><td className="mono">clonefile / fcopyfile</td></tr><tr><td>Windows</td><td><span className="support tested"><span /> Built and tested</span></td><td className="mono">CopyFileExW</td></tr></tbody></table></div><p className="os-note">These paths come from Rust’s standard library. The OS decides whether the kernel can use them. No zero-copy claim is made; buffered copy is the fallback.</p></div><div className="limits-grid">{limits.map(([title, detail]) => <article key={title}><span>↗</span><div><h3>{title}</h3><p>{detail}</p></div></article>)}</div>
      </Chapter>
      <section className="quickstart" id="quickstart"><div className="quickstart-title"><div className="eyebrow">FROM SOURCE TO FIRST SYNC</div><h2>Start with a safe preview.</h2><p>You’ll need the <a href="https://github.com/DtronicE/curex">cureX source repository</a> and Rust 1.89 or newer.</p></div><Tabs value={platform} onValueChange={setOs}><TabsList className="os-tabs" aria-label="Quickstart operating system"><TabsTrigger value="linux">Linux <span className="tab-dot" /></TabsTrigger><TabsTrigger value="macos">macOS</TabsTrigger><TabsTrigger value="windows">Windows</TabsTrigger></TabsList>{(['linux', 'macos', 'windows'] as const).map((value) => <TabsContent value={value} key={value} className="quickstart-content"><div className="platform-note">{value === 'macos' ? 'macOS: not yet tested.' : value === 'windows' ? 'Windows: built and tested.' : 'Linux: built and tested.'} {value === 'windows' ? 'Use PowerShell. Install the Visual Studio C++ Build Tools requested by rustup.' : 'Run these commands from the cureX source directory.'}</div><div className="quick-code"><div className="quick-code-header"><span>01 <span>BUILD & EXPLORE</span></span><CopyButton text={quickCommand} label="Copy quickstart build commands" /></div><pre>{quickCommand}</pre></div><div className="quick-code"><div className="quick-code-header"><span>02 <span>PREVIEW, SYNC &amp; VERIFY</span></span><CopyButton text={runCommand} label="Copy sync commands" /></div><pre>{runCommand}</pre></div></TabsContent>)}</Tabs><div className="exit-codes"><span>EXIT CODES</span><span><code>0</code> Success</span><span><code>1</code> Verify found differences</span><span><code>2</code> Error</span></div><p className="release-note">Prebuilt archives aren’t published yet. Source builds only for now.</p></section>
      <section className="about" id="about"><div className="about-label"><span className="small-label">A NOTE FROM THE BUILDER</span><div className="owner-monogram" aria-hidden="true">E<span>↗</span></div><span className="owner-caption">ELIPENDA / CUREX</span></div><div><h2>Hi, I’m Elipenda.</h2><p>I built cureX, a Rust tool that syncs large folders by copying only the data that changed, and checks every file before replacing it.</p><div className="contact-links"><a href="mailto:mzirayelipenda18@gmail.com"><Mail size={17} /><span><strong>Email me</strong><span>mzirayelipenda18@gmail.com</span></span><ArrowUpRight size={15} /></a><a href="https://github.com/DtronicE" target="_blank" rel="noopener noreferrer"><Github size={17} /><span><strong>Find me on GitHub</strong><span>@DtronicE</span></span><ArrowUpRight size={15} /></a><a href="https://wa.me/255748549365" target="_blank" rel="noopener noreferrer"><MessageCircle size={17} /><span><strong>Chat on WhatsApp</strong><span>0748549365 · Tanzania (+255)</span></span><ArrowUpRight size={15} /></a></div></div></section>
    </main>
    <footer className="footer"><div className="footer-inner"><a href="#" className="wordmark">cure<span>X</span></a><p>Change less. Verify everything.</p><span className="footer-version">v0.1.0 / BUILT WITH RUST</span><div className="theme-picker" role="group" aria-label="Site color theme">{(['dark', 'green', 'blue', 'light'] as const).map((value) => <button key={value} className={`theme-button theme-${value}`} disabled={!mounted} aria-pressed={theme === value} aria-label={`${value} theme`} onClick={() => setTheme(value)}>{value === 'light' ? <Sun size={14} /> : <Moon size={14} />}<span>{value}</span></button>)}</div></div></footer>
  </>;
}
