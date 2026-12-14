---
type: result
summary: A target with finite Barron norm is approximated in squared error over a ball by a one-layer sigmoidal network to within a constant over the number of units, with no factor of the dimension.
rigor: proved
kind: proposition
provenance: published
source: "[[mukerjee2026approximation]]"
locator: "Theorem 2.6"
assumes: ["[[Two-layer network (definition)]]", "[[Bounded measurable sigmoidal activation]]", "[[Finite Barron norm]]"]
independent-of: [data, initialization, objective, algorithm, regime]
quantity: ["[[Approximation error]]"]
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let the target $f^\star$ have a [[Finite Barron norm|finite Barron norm]] $\lVert f^\star\rVert_{\mathrm{B}}$, let $\mu$ be a probability measure supported on the ball $\mathcal{G}_r = \{x : \lVert x \rVert \leq r\}$ of radius $r > 0$, and let the activation $\varphi$ be [[Bounded measurable sigmoidal activation|bounded, measurable and sigmoidal]]. Then for every integer $m \geq 1$ there is a [[Two-layer network (definition)|one-layer network]] $f_m$ with $m+1$ neurons such that

$$\int_{\mathcal{G}_r} \bigl(f_m(x) - f^\star(x)\bigr)^2 \, \mathrm{d}\mu(x) \leq \frac{4\,r^2\,\lVert f^\star\rVert_{\mathrm{B}}^2}{m}.$$

The bound has no factor of the input dimension $d$: for a fixed Barron norm it is the same in every dimension, and the squared error falls as $1/m$.

> [!notation]
> - $\mu$ — the probability measure supported on the ball $\mathcal{G}_r$.
> - $r$ — the radius of the ball on which the error is measured.
> - $\mathcal{G}_r$ — the closed ball of radius $r$ centred at the origin.

```quote
Theorem 2.6 ( Barron, (1993) , Proposition 1) . Let $f:\mathbb{R}^{d}\to\mathbb{R}$ be a function with finite Barron norm, and let $\mu$ be any probability measure supported on $B_{r}$ for some $r>0$. Let $\sigma$ be a sigmoidal activation. Then for any integer $m\geq 1$, there exists a $1$-layer feedforward neural network $F_{m}$, with $m+1$ neurons, such that

$$\int_{B_{r}}\bigl(F_{m}(\mathbf{x})-f(\mathbf{x})\bigr)^{2}\,\mu(d\mathbf{x})\leq\frac{4\,r^{2}\,\|f\|_{B}^{2}}{m}.$$
```

## Proof

The survey states this as Theorem 2.6 and attributes it to Barron (1993), Proposition 1; the proof is in that paper and the survey does not reproduce it. It is a bound on the squared error of a network chosen after the target, not a statement about a trained network.

## Remarks

- The survey counts the neurons as $m+1$; the wiki's $m$ is the hidden width.
- The bound is an integrated squared error against one probability measure on the ball, not a uniform bound on it, and the target class is the functions with finite Barron norm. The hypothesis is a smoothness condition, stronger than continuity: a merely continuous target need not have a finite Barron norm. For the larger class of continuous targets the theorem of [[A non-polynomial activation makes a single hidden layer a universal approximator]] applies, but without a rate.
- The rate is the one that makes [[Barron space]] useful: a class of targets whose Barron norm is bounded is approximated at a rate independent of the dimension, in contrast with the general continuous case.
