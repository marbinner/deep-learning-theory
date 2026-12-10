---
type: assumption
summary: The stored patterns are binary, each of the $N$ components of each pattern is $+1$ or $-1$ with probability $1/2$ independently of every other component.
axis: data
models: ["[[Hopfield network]]"]
source: "[[demircigil2017model]]"
locator: "Section 1"
review: draft
---

The $M$ stored patterns of the associative memory are **uniformly random binary patterns**: each pattern $\xi^\mu$ is a vector in $\{-1, +1\}^N$, and every component $\xi^\mu_i$ equals $+1$ or $-1$ with probability $\frac{1}{2}$, all components independent of one another.

> [!notation]
> - $N$ — the number of neurons of the associative memory.
> - $M$ — the number of stored patterns of the associative memory.
> - $\xi^\mu$ — stored pattern $\mu$ of the associative memory: a vector in $\{-1, +1\}^N$; $\xi^\mu_i$ is its $i$th component.
> - $\mu$ — an index over the stored patterns.

```quote
In most of the test scenarios for associative memories the patterns are chosen independent and identically distributed [...] More precisely, it is assumed that ${\mathbb{P}}(\xi_{i}^{\mu}=1)={\mathbb{P}}(\xi_{i}^{\mu}=-1)=\frac{1}{2}\quad\mbox{for all \(i\) and \(\mu\)}$ and that all $(\xi_{i}^{\mu})_{i,\mu}$ are i.i.d.
```

## Remarks

- The source states the condition this way for the test scenarios of associative memories and proves its theorems under it ([[demircigil2017model]], Section 1).
- [[krotov2016dense]] use the same random patterns in their capacity computation: each element of the memories is $\pm 1$ with equal probability ([[krotov2016dense]], Section 2).
- The patterns of the continuous modern Hopfield network are not binary, and the pattern-separation condition of [[A modern Hopfield network stores exponentially many patterns in the dimension of the associative space]] is stated for random patterns on a sphere instead ([[ramsauer2020hopfield]], Theorem 3); see [[Continuous patterns on a sphere]].