---
type: assumption
summary: The target is a ReLU network of depth L and width m with bounded weights, the inputs have norm at most one, and the random network has twice the depth and polynomial width.
axis: [data, target, architecture, initialization]
source: "[[malach2020proving]]"
locator: "Section 2"
review: draft
---

The input space is $\mathcal{X} = \{x \in \mathbb{R}^d : \lVert x \rVert \le 1\}$. The target $F$ is a ReLU network of depth $L$ and width $m$, with weight matrices $W^{(1)},\dots,W^{(L)}$ that satisfy $\lVert W^{(l)} \rVert \le 1$ and $\max_{i,j} \lvert W^{(l)}_{i,j} \rvert \le 1/\sqrt{m_{l-1}}$ for every layer $l$, where $m_0 = d$ and $m_l = m$ for $l \ge 1$. The random network $G$ has depth $2L$ and width polynomial in $d$, $m$, $L$, $1/\varepsilon$ and $\log(1/\delta)$, and its weights are drawn independently from the uniform distribution on $[-1,1]$.

> [!notation]
> - $F$ — the target network: the ReLU network whose function the subnetwork is to approximate.
> - $G$ — the random network that is pruned.
> - $\varepsilon$ — the accuracy to which the subnetwork approximates the target.
> - $\delta$ — the failure probability of the approximation statement.

## Remarks

- The source writes the target width as `n`; here it is $m$ because the wiki uses $m$ for the width of a network. The source states the theorem with one width for every layer for convenience and says that different widths extend it.
- The source notes that the uniform initialization on $[-1,1]$ is not Xavier initialization: the weights are not scaled by the width. It says the theorem extends to any uniform distribution on an interval around zero after rescaling the output.
