---
type: result
summary: If the input dimension exceeds twice the smoothness, no ReLU network with an induced infinity-norm product bound on its layer norms approximates the Hölder ball faster than the budget times the square root of the depth to a negative power.
rigor: proved
kind: theorem
provenance: published
source: "[[jiao2023approximation]]"
locator: "Theorem 3.2, part (2)"
assumes: ["[[Target in a Holder ball on the unit cube]]", "[[Rectified linear activation]]", "[[The weights of a ReLU network satisfy an induced infinity-norm product bound]]"]
independent-of: [data, initialization, objective, algorithm, regime]
uses: ["[[Approximation error (definition)]]"]
quantity: ["[[Approximation error (definition)]]"]
models: []
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Approximation with stable intermediate layers]]"]
review: draft
---

Let the target range over the unit ball of the Hölder class of index $\alpha$ on the unit cube, as in [[Target in a Holder ball on the unit cube]], with $d > 2\alpha$, and let the network range over the class of [[Rectified linear activation|ReLU]] networks of any width $W \ge 2$, any depth $L$ and norm constraint $\kappa(\theta) \le \kappa_\star \ge 1$ in the induced infinity norm. Then the worst-case [[Approximation error (definition)|approximation error]] over the class satisfies

$$\sup_{f} \inf_{g} \lVert f - g \rVert_{C([0,1]^{d})} \gtrsim (\kappa_\star\sqrt{L})^{-2\alpha/(d-2\alpha)},$$

the supremum over the unit ball of the target class and the infimum over the network class, and with a constant that depends only on $d$ and $\alpha$. The bound holds for every width at least two and every depth, and is derived from an upper bound on the [[Rademacher complexity (definition)|Rademacher complexity]] of the class that is independent of the width but depends on the depth; the depth enters the rate against the network, and the budget $\kappa_\star$ slows it.

```quote
If $d>2\alpha$, then for any $W,L\in\mathbb{N}$, $W\geq 2$ and $K\geq 1$, $$\mathcal{E}(\mathcal{H}^{\alpha},\mathcal{N}\mathcal{N}(W,L,K))\gtrsim(K\sqrt{L})^{-2\alpha/(d-2\alpha)}.$$ [...] We note that the (implied) constants in the theorem only depend on $d$ and $\alpha$. We also note that the lower bound is derived from the upper bound of Rademacher complexity in Lemma 2.3, which is independent of the width $W$.
```

> [!notation]
> - $\kappa_\star$ — the budget on the norm constraint $\kappa(\theta)$ of the network class; the source writes the constraint with the Greek letter kappa and the budget with the capital letter K, which the wiki reserves for a kernel.

> [!notation]
> - $g$ — the function computed by a network of the constrained class: the infimum runs over the functions of the class; the source writes the network with the Greek letter phi, which the wiki writes as $\varphi$ for the activation, so this note writes the computed function with $g$.

## Proof

The source's Section 3: an upper bound on the Rademacher complexity of the norm-constrained class (the source's Lemma 2.3), which is independent of the width but depends on the depth, converted into a lower bound on the approximation error over the Hölder ball.

## Remarks

- This is the counterpart of [[A norm-constrained ReLU network approximates a Holder target with error of order K to the minus alpha over d plus one]]: the two exponents do not match, and the source lists closing the gap as future work.
- The lower bound needs $d > 2\alpha$, so it says nothing about targets whose smoothness is large relative to the dimension ($d \le 2\alpha$); the explicit-constant version of the source holds only for $\alpha = 1$.
- The bound is on the worst case over the target ball: it does not say that a particular target cannot be approximated faster.