---
type: result
kind: theorem
rigor: proved
provenance: published
summary: Every two-layer network with at most a super-polynomial number of neurons and polynomial activations of bounded degree has squared error bounded below on the hierarchical target.
source: "[[allen2020backward]]"
locator: "Theorem H.6"
models: ["[[Teacher-student setup]]"]
assumes: ["[[Isotropic Gaussian covariates]]", "[[Hierarchical target network]]", "[[Two-layer network with at most a super-polynomial number of neurons]]", "[[Depth grows slower than log log of the dimension]]"]
independent-of: [algorithm]
about: ["[[Role of depth in feature learning]]", "[[Limitations of the kernel regime]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let the inputs be [[isotropic Gaussian covariates|isotropic Gaussian]] in $\mathbb{R}^d$ and let the target be a [[hierarchical target network]] of depth $L = o(\log\log d)$ with $m_2 = d$, $m_3 = \dots = m_L = 1$, $W^\star_{2,1} = I_d$, the weight vectors $W^\star_{\ell,0}, W^\star_{\ell,1}, W^\star_{\ell,2}$ equal to $(1/\sqrt d, \dots, 1/\sqrt d)$, and the weight matrices $W^\star_{\ell,j}$ with $j > 2$ equal to $1$. Then every [[two-layer network with at most a super-polynomial number of neurons]] has squared error

$$\mathbb{E}_{x \sim \mathcal{N}(0, I_d)}\bigl(h(x) - G^\star(x)\bigr)^2 \ge \frac{\alpha_L^2}{2^{2^{O(L)}}} .$$

```quote
#### Theorem H.6 .

For any two-layer neural network of form $h(x)=\sum_{i=1}^{r}a_{i}\widetilde{\sigma}_{i}(\langle w_{i},(x,S_{1}(x))+b_{i}\rangle)$, with $r\leq d^{2^{o(L)}}$ and each $\widetilde{\sigma}_{i}$ is any polynomial of maximum degree $2^{L-1}$, we have that

$\displaystyle\operatornamewithlimits{\mathbb{E}}_{x\sim\mathcal{N}(0,\mathbf{I})}(h(x)-G^{\star}(x))^{2}\geq\frac{\alpha_{L}^{2}}{2^{2^{O(L)}}}\kern 5.0pt.$

(Since $\widetilde{\sigma}_{i}$ is degree $2^{L-1}$ over $S_{1}(x)$, the final degree of $h(x)$ is $2^{L}$ in $x$; this is the same as our $L$-layer DenseNet in the positive result.)
```

> [!notation]
> - $h$ — the predictor of the two-layer network.

## Proof

In the source, Appendix H.2, Theorem H.6, whose proof is via Lemma H.5 of Section H.2.1. The proof writes the target as a power of the fourth power of the input norm, of degree $2^L$, plus a function of degree at most $2^L - 1$, and applies the technical lemma of the appendix, which bounds how well a polynomial of lower degree can approximate it.

## Remarks

- This is a lower bound on what a two-layer network can represent with a given number of neurons, not on what training finds: the bound is on every network of the given form, so no choice of training rule can make one reach a smaller error. The source compares this with its positive result, which learns the same target in polynomial time and samples, and concludes that the hierarchical network learns this function class more efficiently (Section H.2).
- The hard instance is the width-$d$ one displayed before Theorem H.6, not the sparse width-one instance of the companion kernel bound. The source notes that its positive result learns this target in polynomial time (Section H.2), so the lower bound is for a target that the deep learner does learn.
- The same appendix proves the analogous bound for a two-layer network that reads the input alone, with activations of degree at most $2^L$, on the width-one target (Theorem H.7).
