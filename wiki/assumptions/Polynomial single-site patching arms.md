---
type: assumption
summary: With k sites patched one at a time, the reachable set is k curves through the clean configuration and every coordinate on arm i is a polynomial in the swept coordinate.
axis: architecture
source: "[[kadu2026what]]"
locator: "Section 3, before and in Proposition 3"
review: draft
---

With $k$ sites patched one at a time on a [[Patching chart|patching chart]], the reachable set is $k$ curves through the clean configuration. On arm $i$ a coordinate $\tau$ of the patched site is swept, while upstream coordinates stay clean and downstream coordinates recompute; every coordinate on arm $i$ is a polynomial in $\tau$, and $\nu_i$ is the highest total degree among them, with $\nu_i = 1$ for a straight arm. A hypothesis that is a polynomial of total degree at most $r$ restricts on arm $i$ to a one-variable polynomial of degree at most $r\nu_i$.

```quote
With $k$ sites patched one at a time, the reachable set is $k$ curves through the clean state. On arm $i$ the patched coordinate is swept, upstream coordinates stay clean and downstream ones recompute. When every coordinate on arm $i$ is a polynomial in the swept coordinate, write $\eta_{i}$ for the highest degree among them; $\eta_{i}=1$ for a straight arm. A degree-$d$ hypothesis then becomes a one-variable polynomial of degree at most $d\eta_{i}$ on that arm.
```

> [!notation]
> - $\tau$ — the swept coordinate of the patched site on arm $i$; the source writes `t`.
> - $\nu_i$ — the highest degree among the polynomial coordinates on arm $i$, at least 1; the source writes `\eta_i`.
> - $r$ — the total degree of the polynomial hypothesis class; the source writes `d`.

## Remarks

The degrees must include all downstream recomputation: for a chain of edges of degree $p$, patching an upstream site leaves a downstream coordinate of degree $p^2$ (Appendix B). The assumption fixes the form of the arms, not a particular architecture of the full model; the source says the results concern these polynomial arms in the chosen coordinates (Remark 4).
