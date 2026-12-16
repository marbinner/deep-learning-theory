---
type: result
summary: "For two fixed vectors with norm ratio r, whose cosine similarity lies below 2r/(1+r^2), one random Gaussian weight and bias layer with ReLU activation increases their cosine similarity with probability at least 1-O(1/m)."
rigor: proved
kind: theorem
provenance: published
source: "[[liang2022mind]]"
locator: "Theorem 1"
assumes: ["[[Random Gaussian ReLU layer]]", "[[Wide output layer]]"]
independent-of: [data, target, objective, algorithm]
explains: ["[[Modality gap]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let $u,v\in\mathbb{R}^d$ be two fixed vectors with $\lVert u\rVert = r\lVert v\rVert$ for some $r>0$, and pass each through one layer $\varphi(W\cdot+b)$ with the [[ReLU]] activation as in [[Random Gaussian ReLU layer]], where $W\in\mathbb{R}^{m\times d}$ and $b\in\mathbb{R}^m$ have independent entries drawn from $\mathcal{N}(0,1/m)$. If $\cos(u,v) < 2r/(1+r^2)$, then

$$\cos\bigl(\varphi(Wu+b),\varphi(Wv+b)\bigr) > \cos(u,v)$$

with probability at least $1 - O(1/m)$.

```quote
Suppose $u,v\in\mathbb{R}^{d_{\mathrm{in}}}$ are any two fixed vectors such that $\mathinner{\!\left\lVert u\right\rVert}=r\mathinner{\!\left\lVert v\right\rVert}$ for some $r>0$, $\mathbf{W}\in\mathbb{R}^{d_{\mathrm{out}}\times d_{\mathrm{in}}}$ is a random weight matrix where each element $\mathbf{W}_{k,l}\sim\mathcal{N}(0,d_{\mathrm{out}}^{-1})$ for $k\in[d_{\mathrm{out}}]$, $l\in[d_{\mathrm{in}}]$, and $\mathbf{b}\in\mathbb{R}^{d_{\mathrm{out}}}$ is a random bias vector such that $\mathbf{b}_{k}\sim\mathcal{N}(0,d_{\mathrm{out}}^{-1})$ for $k\in[d_{\mathrm{out}}]$.
If $\cos(u,v)<\left(\frac{1}{2}\left(r+\frac{1}{r}\right)\right)^{-1}$, then the following holds with probability at least $1-O(1/d_{\mathrm{out}})$.

$\displaystyle\cos(\phi(\mathbf{W}u+\mathbf{b}),\phi(\mathbf{W}v+\mathbf{b}))>\cos(u,v).$
```

> [!notation]
> - $u$, $v$ — the two fixed input vectors of the layer, in $\mathbb{R}^d$.
> - $r$ — the ratio of the norms, $\lVert u\rVert = r\lVert v\rVert$.

## Proof

In the source, Appendix D: Lemma 3 bounds the expected inner product of the rectified outputs from below by $(1+u^\top v)/2$; the proof of Theorem 1 applies Chebyshev's inequality to the norms and inner products of the outputs and uses the bound on $\cos(u,v)$ to show that, with probability at least $1-O(1/m)$, the cosine after the layer exceeds the cosine before it.

## Remarks

- The source writes the activation as `\phi`, the input width as `d_{\mathrm{in}}`, the output width as `d_{\mathrm{out}}`, and the vectors as `u`, `v`; this note writes $\varphi$, $d$, $m$, $u$ and $v$.
- The condition $\cos(u,v) < \left(\frac{1}{2}(r+1/r)\right)^{-1}$ equals $\cos(u,v) < 2r/(1+r^2)$; the source explains that the bound excludes vectors whose cosine similarity is already so close to one that adding the random bias can decrease it.
- The theorem is about one layer applied once to two fixed vectors; it does not by itself prove that the embeddings of a deep trained encoder occupy a cone, nor that the two encoders of a multimodal model form different cones. The source compares the theorem with the increase of pairwise cosine similarity with depth in Figure 2(b).
- The probability bound is $1-O(1/m)$ with no explicit lower bound on the width $m$; the source states the result for a large number of nodes in the output layer ([[Wide output layer]]).
