---
type: assumption
summary: The hidden width of the two-layer ReLU network is at least the maximum of n over d0 and a logarithmic term in n over epsilon d0, the mild overparameterization of Theorem 5.
axis: regime
source: "[[karhadkar2024mildly]]"
locator: "Theorem 5"
review: draft
---

The hidden width $d_1$ of the two-layer ReLU network satisfies

$$d_1 \ge \max\left(\frac{n}{d_0}, \Omega\left(\log\left(\frac{n}{\varepsilon d_0}\right)\right)\right),$$

where $n$ is the number of training points, $d_0$ the input dimension and $\varepsilon > 0$ the fraction of activation regions the statement bounds. This is the width condition of [[karhadkar2024mildly]]'s Theorem 5, stated there as part of the theorem rather than as a named assumption; the note records it as a condition so that the theorem's note can name it.

```quote
Theorem 5. Let $\epsilon>0$. If $d_{1}\geq\max\left(\frac{n}{d_{0}},\Omega\left(\log\left(\frac{n}{\epsilon d_{0}}\right)\right)\right)$, then for generic datasets $(X,y)$, the following holds.
```

> [!notation]
> - $\varepsilon$ — the fraction of activation regions that the statement bounds, as the source writes it; a parameter of the statement and not of the network.
> - $d_1$ — the hidden width of the two-layer network, as the source writes it; the wiki's registry uses $m$ for a width, and this note keeps the source's $d_1$ because the source's symbols distinguish the input dimension $d_0$ from the hidden widths $d_l$.

## Remarks

- The condition is on the regime and not on the data: it says nothing about the dataset beyond its size $n$ and input dimension $d_0$.
- It is milder than the extreme over-parameterization $d_1 = \Omega(n^2)$ that sends a network into the lazy-training regime; the source says its theorems hold under mild over-parameterization $d_1 = \Omega(n \log n)$ or even $d_1 = \Omega(1)$ for high-dimensional inputs (Section 1).
- The two terms of the maximum play different roles: $d_1 \ge n/d_0$ is what makes the Jacobian of the parameterization map able to have full rank, and the logarithmic term is what makes the fraction of bad activation regions small.
