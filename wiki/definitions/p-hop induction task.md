---
type: definition
kind: object
axis: [data, target]
summary: A sequence task in which a model backtracks from the last position to the position after the most recent earlier occurrence of the current symbol for a fixed number of hops.
source: "[[xue2026beyond]]"
locator: "Section 4.1 and Appendix E.1.1"
review: draft
---

The **$p$-hop induction task** takes a sequence $v$ of length $N$ over a finite alphabet and a hop count $h$. Starting from the last position of $v$, the model repeatedly jumps to the position after the most recent earlier occurrence of the symbol at the current position; after $h$ such backtracking steps it must output the symbol at the resulting position. The source generates sequences with a valid $h$-hop chain and fills the rest with random symbols; its experiments use $h=4$, an alphabet of four symbols and sequences of length 12.

```quote
$p$-hop induction. We consider the problem studied in (Sanford et al., 2024; Saunshi et al., 2025). In this task, an input is a sequence over a finite alphabet. Starting from the last position, the model repeatedly “backtracks” by jumping to the position after the most recent earlier occurrence of the current symbol; after $p$ such steps, it must output the symbol at the resulting location.
```

> [!notation]
> - $v$ — the input sequence.
> - $N$ — the length of the input sequence.
> - $h$ — the number of backtracking hops; the source writes it `p`, which is the number of parameters in the wiki. The task name keeps the source's `p-hop` spelling.

## Remarks

- The source splits instances into in-distribution and out-of-distribution by the parity of the sum of the hop indices visited during backtracking (Section 4.1); the task itself is the same in both distributions.
- The source describes the task as a form of multi-step retrieval; this note is for the $4$-hop version of [[xue2026beyond]].
