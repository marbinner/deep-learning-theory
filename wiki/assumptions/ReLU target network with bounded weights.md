---
type: assumption
summary: The target is the function of a bias-free ReLU network of given depth and width whose weight matrices are bounded in the spectral norm and entry by entry.
axis: target
source: "[[malach2020proving]]"
locator: "Theorem 2.1"
review: draft
---

The target is the function $F$ of a [[bias-free fully connected ReLU network]] of depth $L$ with a scalar output, whose hidden layers all have width $m$. Its weight matrices $W^{(1)},\dots,W^{(L)}$ are bounded in two ways: for every layer $l$,

$$\lVert W^{(l)} \rVert \le 1 \qquad\text{and}\qquad \max_{i,j} \lvert W^{(l)}_{i,j} \rvert \le \frac{1}{\sqrt{m_{l-1}}},$$

where the norm is the spectral norm, $m_0 = d$ and $m_l = m$ for $l \ge 1$.

> [!notation]
> - $F$ — the target network: the ReLU network whose function the subnetwork is to approximate.

```quote
Let $F$ be some target network of depth $l$ such that for every $i\in[l]$ we have $\|W^{F(i)}\|_{2}\leq 1$,$\|W^{F(i)}\|_{\max}\leq\frac{1}{\sqrt{n_{in}}}$ (where $n_{in}=d$ for $i=1$ and $n_{in}=n$ for $i>1$).
```

## Remarks

- The source writes the target width as `n`; here it is $m$ because the wiki uses $m$ for the width of a network. The source states the theorem with one width for every layer for convenience and says that different widths extend it.
- There is no noise: the labels are the values of $F$.
