---
type: result
summary: At a minimum of a ReLU network, positive rescaling of a hidden neuron leaves the function unchanged but changes the epsilon-weight, trace-weight and expected-weight flatness measures.
rigor: proved
kind: theorem
provenance: published
source: "[[yi2019positively]]"
locator: "Theorem 3.2"
assumes: ["[[Bias-free fully connected ReLU network]]", "[[A minimum with a nonzero Hessian]]"]
independent-of: [data, target, initialization, algorithm, regime]
quantity: ["[[Sharpness (definition)]]"]
about: ["[[Flat minima]]"]
review: draft
---

For a [[Bias-free fully connected ReLU network]] at a [[A minimum with a nonzero Hessian|minimum with a nonzero Hessian]], multiplying the incoming weights of a hidden neuron by a positive factor and dividing its outgoing weights by the same factor leaves the function computed by the network unchanged. The three standard weight flatness measures of the source — $\varepsilon$-weight flatness, trace-weight flatness (the trace of the loss Hessian) and expected-weight flatness — take different values after such a positive rescaling. In particular, the trace of the Hessian can be made arbitrarily large as the factor tends to zero.

> [!notation]
> - $\varepsilon$ — the radius of the ball used in the epsilon-weight flatness measure.
> - $\alpha$ — the positive rescaling factor in the proof of the trace-weight case.
> - $A$ — a block of the Hessian in the source's block partition.

```quote
#### Theorem 3.2

The three weight flatness defined in Definition 2.1 are not PSI-variables.

Proof.
First, we prove the non-PSI property of $F_{\varepsilon\text{-weight}}(w)$.
Suppose that $O_{1,s},\cdots,O_{h,s}$ are the hidden nodes at layer-$s$. For fixed weight vector $w$ with non-zero elements, there exist a positively scaling transformation $\phi_{c}(w)$ with $c=(1,\cdots,1,c_{1,s},\cdots,c_{h,s},1,\cdots,1)$ to make $w^{\prime}=\phi_{c}(w)$.
```

## Proof

The source proves each of the three non-invariance claims separately (Theorem 3.2). For the trace measure it rescales one neuron's incoming and outgoing weights by factors $\alpha^{-1}$ and $\alpha$, which conjugates the Hessian by a block-diagonal matrix with blocks $\alpha^{-1}I$ and $\alpha I$; the trace becomes the trace of $\alpha^{-2}A_1 + \alpha^2 A_2 + A_3$, and since the minimum has a positive diagonal block trace, the trace tends to infinity as $\alpha$ tends to zero.

## Remarks

- The three measures are those of Definition 2.1 of the source; the statement is about their failure of invariance, not about whether they correlate with generalization in a fixed parameterization.
- The source states the general principle as Theorem 3.1: any measure of a ReLU network that is not invariant to all positive rescalings takes different values on two parameter vectors that compute the same function.
