---
type: result
summary: A dense network of width t with a random bottom layer needs width exponential in the subspace dimension k, and samples exponential in k over epsilon, to learn an L-Lipschitz target on a k-dimensional subspace to epsilon uniform error.
rigor: proved
kind: theorem
provenance: published
source: "[[baykal2022theoretical]]"
locator: "Theorem 4.3"
assumes: ["[[Inputs uniform on a low-dimensional subspace]]"]
independent-of: [objective, algorithm, regime]
shows: ["[[Universal approximation property]]"]
quantity: ["[[Approximation error (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Expressivity of mixture of experts]]", "[[Approximation rates]]"]
review: draft
---

Consider learning $L$-Lipschitz functions on $[-1,1]^d$ to $\ell_\infty$ error $\varepsilon$ when the inputs are sampled from a uniform distribution over an unknown $k$-dimensional subspace of $\mathbb{R}^d \cap [-1,1]^d$ ([[Inputs uniform on a low-dimensional subspace]]). A dense model of width $n_{\mathrm{final}}$ with a random bottom layer requires

$$n_{\mathrm{final}} = \Omega\left(\frac{(\sqrt{d}L)^k}{(C\varepsilon)^k}\right)$$

for a constant $C > 0$, and $\Omega\bigl(k(\sqrt{d}L)^k \log(2\sqrt{d}L/C\varepsilon)/(C\varepsilon)^k\bigr)$ samples, to learn the class. The width and the sample count are exponential in the subspace dimension $k$: for the same accuracy the sparse learner of [[An LSH-routed sparse network matches the approximation power of a dense network on a low-dimensional subspace]] computes each input in $O(dk\log(1/\varepsilon))$ time against the dense model's $\Omega\bigl(d(2\sqrt{d}/C\varepsilon)^k\bigr)$, and the two differ exponentially in $1/\varepsilon$ (Eq. (1) of the source).

```quote
#### Theorem 4.3 .

Consider the problem of learning $L$-Lipschitz functions on $[-1,1]^{d}$ to $\ell_{\infty}$ error $\epsilon$ when the inputs to the function are sampled from a uniform distribution over an unknown $k$-dimensional subspace of $\mathbb{R}^{d}\cap[-1,1]^{d}$.
A dense model of width $t$ with a random bottom layer requires

$$t=\Omega\left(\frac{(\sqrt{d}L)^{k}}{(C\epsilon)^{k}}\right),$$

for a constant $C>0$ to learn the above class of functions. The number of samples required is

$$\Omega\left(\frac{k(\sqrt{d}L)^{k}\log(2\sqrt{d}L/C\epsilon)}{(C\epsilon)^{k}}\right).$$
```

> [!notation]
> - $n_{\mathrm{final}}$ — the width of the final layer of the dense model: the number of units of its random bottom layer; the source writes it `t`, which this wiki renames because $t$ is training time.
> - $C$ — a constant, positive (the source writes `$C > 0$` and says nothing further about it).
> - $\varepsilon$ — the target uniform error of the approximation, as the source's `\epsilon`.

## Proof

The source states the theorem in its Section 4 and defers the proof to the appendix. The argument is a counting one: the number of distinct functions the dense model can compute is exponential in its number of parameters measured in bits, and the source constructs a large family of target functions that are pairwise far apart; a model that learns the wrong function of the family incurs a large error, which bounds the width from below.

## Remarks

- The lower bound is for a dense model with a random bottom layer, not for every dense network: a dense network whose bottom layer is learned is not covered.
- The bound is worst-case over the class of $L$-Lipschitz functions on the support; targets outside the class are not covered.
- The theorem is the dense counterpart of [[An LSH-routed sparse network matches the approximation power of a dense network on a low-dimensional subspace]]: the source reads the two together as saying that the sparse and the dense model match in size and sample complexity, while the sparse model is exponentially more efficient at inference (Section 4 of the source).
- The source writes the bottom-layer width as `t` and the error as `\epsilon`; the statement here renames the width to $n_{\mathrm{final}}$, because $t$ is training time in this wiki, and writes the error $\varepsilon$, the wiki's spelling.