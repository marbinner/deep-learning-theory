---
type: result
summary: In a deep linear network with thresholds and Gaussian noise, and a realizable linear truth of rank r, the learning coefficient is half the output width plus a rational function of the layer widths and r.
rigor: proved
kind: theorem
provenance: published
source: "[[aoyagi2025singular]]"
locator: "Definition 4 and Theorem 4"
assumes: ["[[Deep linear network with thresholds (definition)]]", "[[Realizable truth]]", "[[Gaussian likelihood with an inverse temperature]]", "[[Analytic negative log likelihood]]", "[[Relatively finite variance]]", "[[A smooth prior positive at a true parameter]]"]
independent-of: [algorithm]
uses: ["[[Learning coefficient (definition)]]"]
quantity: ["[[Learning coefficient (definition)]]"]
models: ["[[Deep linear network]]"]
about: ["[[Singular learning theory]]"]
review: draft
---

Take the [[Deep linear network with thresholds (definition)|deep linear network with thresholds]] with $L$ layers and layer widths $m_0 = d, m_1, \dots, m_L = c$, so that every layer is affine and the network computes an affine function of its input. Let the target be a linear function whose matrix has rank $r$ and can be written as the linear part of such a network, so that the truth is [[Realizable truth|realizable]]. Let the training inputs have a continuous positive density on its domain, with positive total mass, as in Theorem 3 of the source. Let the labels be Gaussian around the network output with variance one ([[Gaussian likelihood with an inverse temperature]] at inverse temperature $\beta = 1$), and let the prior satisfy [[A smooth prior positive at a true parameter]].

Write the widths in the source's reverse layer order as $h_s = m_{L+1-s}$ for $s = 1, \dots, L+1$, so that $h_1 = c$ is the output width and $h_{L+1} = d$ is the input width, and set $M^{(s)} = h_s - r$. Let $\mathcal{M} = \{S_1, \dots, S_{k+1}\}$ be the set of indices of the smallest values of $M^{(s)}$ as in Definition 4 of the source, let $q$ be the integer with

$$q - 1 < \frac{1}{k}\sum_{j=1}^{k+1} M^{(S_j)} \le q,$$

and set $a = \sum_{j=1}^{k+1} M^{(S_j)} - (q-1)k$. Define

$$\kappa(h_1, \dots, h_{L+1}, r) = \frac{-r^2 + r(h_1 + h_{L+1})}{2} + \frac{q a + (q-1)\sum_{j=1}^{k+1} M^{(S_j)}}{4} - \frac{1}{4}\sum_{j=1}^{k+1}\bigl(M^{(S_j)}\bigr)^2 .$$

Then the [[Learning coefficient (definition)|learning coefficient]] of the model, truth and prior is

$$\Lambda = \frac{h_1}{2} + \kappa(h_1, \dots, h_{L+1}, r),$$

and its [[Learning coefficient (definition)|multiplicity]] is

$$\mu = a(k - a) + 1.$$

In particular, if some layer has width $r$, so that $M^{(s)} = 0$ for some $s$, then

$$\Lambda = \frac{h_1}{2} + \frac{-r^2 + r(h_1 + h_{L+1})}{2}, \qquad \mu = 1,$$

independent of the remaining hidden layer widths and of the depth, while still depending on the output width $h_1$ and the input width $h_{L+1}$.

> [!notation]
> - $s$ — an index over layers, from $1$ to $L+1$.
> - $h_s$ — the width of layer $L+1-s$ in the source's order: $h_1=m_L=c$ is the output width, $h_{L+1}=m_0=d$ is the input width, and $h_2,\dots,h_L$ are the hidden widths.
> - $r$ — the rank of the true linear map.
> - $M^{(s)}$ — the excess width $h_s-r$ of layer $s$ over the target rank.
> - $\mathcal{M}$ — the set of indices $S_1,\dots,S_{k+1}$ of the smallest excess widths, as in Definition 4 of the source.
> - $q$ — the ceiling of the average of the excess widths over $\mathcal{M}$, the source's $M$.
> - $a$ — the remainder of that average below its ceiling, $\sum_j M^{(S_j)} - (q-1)k$.
> - $\kappa$ — the source's function $\lambda(h_1,\dots,h_{L+1},r)$ in the wiki's notation.
> - $\mu$ — the multiplicity, the source's $\theta$.

```quote
Let $r$ be a natural number
and $M^{(s)}=H^{(s)}-r$ for $s=1,\ldots,L+1$.
Define ${\cal M}\subset\{1,\ldots,L+1\}$
such that

$\displaystyle\ell={\rm Card}({\cal M})-1,\quad{\cal M}=\{S_{1},\ldots,S_{\ell+1}\},$

$\displaystyle M^{(S_{j})}<M^{(s)}\mbox{ for }S_{j}\in{\cal M}\mbox{ and }s\not\in{\cal M},$

$\displaystyle\small{\sum_{k=1}^{\ell+1}M^{(S_{k})}}\geq\ell M^{(s)}\mbox{ for }s\in{\cal M},\sum_{k=1}^{\ell+1}M^{(S_{k})}<\ell M^{(s)}\mbox{ for }s\not\in{\cal M}.$

Let $M$ be the integer such that
$M-1<\dfrac{\sum_{k=1}^{\ell+1}M^{(S_{k})}}{\ell}\leq M,$
and
$a=\sum_{k=1}^{\ell+1}M^{(S_{k})}-(M-1)\ell.$

Let

$\displaystyle\lambda(H^{(1)},H^{(2)},\cdots,H^{(L+1)},r)$

$\displaystyle=$
$\displaystyle\frac{-r^{2}+r(H^{(1)}+H^{(L+1)})}{2}+\frac{a(\ell-a)}{4\ell}+\frac{1}{4\ell}{(\sum_{j=1}^{\ell+1}M^{(S_{j})})^{2}}-\frac{1}{4}\sum_{j=1}^{\ell+1}(M^{(S_{j})})^{2}$

$\displaystyle=$
$\displaystyle\frac{-r^{2}+r(H^{(1)}+H^{(L+1)})}{2}+\frac{Ma+(M-1)\sum_{j=1}^{\ell+1}M^{(S_{j})}}{4}-\frac{1}{4}\sum_{j=1}^{\ell+1}(M^{(S_{j})})^{2}$

and
$\theta(H^{(1)},H^{(2)},\cdots,H^{(L+1)},r)=a(\ell-a)+1.$
[...]
If ${\rm Card}\{s\ |\ M^{(s)}=0\}\geq 1$, then we have
$\lambda(H^{(1)},H^{(2)},\cdots,H^{(L+1)},r)=\frac{-r^{2}+r(H^{(1)}+H^{(L+1)})}{2}$ and
$\theta(H^{(1)},H^{(2)},\cdots,H^{(L+1)},r)=1$.

The log canonical threshold $\lambda$ and its order $\theta$
are as follows.

#### Theorem 4

We have

$\displaystyle\lambda$
$\displaystyle=$
$\displaystyle\frac{H^{(1)}}{2}+\lambda(H^{(1)},H^{(2)},\cdots,H^{(L+1)},r)$

and

$$\theta=\theta(H^{(1)},H^{(2)},\cdots,H^{(L+1)},r).$$
```

## Proof

In the source, Definition 4 and Theorem 4. The proof reduces the Gaussian model's average error to the squared norm of the polynomial map from the weights to the coefficients of the network's linear function (using Theorem 3 to replace the input average by a positive definite quadratic form), removes the threshold variables by a change of variables, and applies the main theorem of Aoyagi's earlier paper on linear networks.

## Remarks

- The source writes the weight matrices as `A^{(s)}`, thresholds as `B^{(s)}`, layer widths as `H^{(1)},\dots,H^{(L+1)}`, the learning coefficient as `\lambda`, its order as `\theta`, the index count as `\ell`, and the function defined in Definition 4 as `\lambda(H^{(1)},\dots,H^{(L+1)},r)`. Here the network has weight matrices $W^{(l)}$ and thresholds $b^{(l)}$ with the wiki's layer order, and the theorem quantities are $h_s$, $\Lambda$, $\mu$, $k$ and $\kappa$. Its prose in Section 4 calls `H^{(1)}` the input units and `H^{(L+1)}` the output units, but its displayed maps go from $\mathbb{R}^{H^{(L+1)}}$ to $\mathbb{R}^{H^{(1)}}$ and its theorem adds $H^{(1)}/2$, so $h_1 = c$ is the output width and $h_{L+1}=d$ the input width.
- The coefficient is independent of the input density $q$, provided $q$ is continuous and positive on its domain $X$ with $\int_X q(x)\,dx>0$, and of the particular target matrix once the rank $r$ and the widths are fixed; the source replaces the input average by constants that do not affect the threshold (Theorem 3).
- A one-output network with a rank-one truth has $h_1 = r = 1$, so the second case gives $\Lambda = (d+1)/2$ for every hidden width.
- The widths are finite and fixed in the statement. No uniformity of the formula in the widths as they grow is asserted; the source does not take a limit in which width grows with sample size.
