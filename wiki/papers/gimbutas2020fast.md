---
type: paper
title: "A fast simple algorithm for computing the potential of charges on a line"
authors: ["Zydrunas Gimbutas", "Nicholas F. Marshall", "Vladimir Rokhlin"]
year: 2020
venue: "Applied and Computational Harmonic Analysis 49(3)"
arxiv: "1907.03873"
doi: "10.1016/j.acha.2020.06.002"
summary: "A fast algorithm for sums of charges over distances on a line, which uses that few decaying exponentials approximate all others with rates in an interval."
review: draft
---

## What it shows

- **Lemma 4.4**: for every $M>1$ and $\varepsilon>0$ there are $O(\log M\,\log\frac1\varepsilon)$ rates in $[1,M]$, such that every $\mathrm{e}^{-rt}$ with $r\in[1,M]$ is approximated for all $t\ge0$ up to $\varepsilon$ by a combination of the exponentials with these rates.
- **Remark 4.1**: the coefficients can be taken to be at most $\sqrt2$.

## Limits

- The constant in the number of rates is not worked out, and there is no lower bound.

> [!notation]
> - $M$ — the largest rate.
> - $r$ — a rate of decay.
> - $\varepsilon$ — the accuracy.
