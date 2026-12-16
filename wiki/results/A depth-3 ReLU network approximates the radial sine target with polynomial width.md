---
type: result
summary: The radial sine target under the Gaussian measure is approximated to L2 error ε by a depth-3 ReLU network with parameters bounded by M_{d,ε} and width O(d^{5/2}(d+log(1/ε))/ε).
rigor: proved
kind: corollary
provenance: published
source: "[[bortolotto2026depth]]"
locator: "Corollary 1.4(ii)"
assumes: ["[[Standard Gaussian measure on inputs]]", "[[Radial sine target]]", "[[Bounded parameters of a ReLU network]]", "[[Rectified linear activation]]"]
independent-of: [initialization, objective, algorithm, regime]
quantity: ["[[Approximation error (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Depth separation with bounded precision]]"]
review: draft
---

For every even dimension $d$ above a threshold and every $\varepsilon$ below a small constant, let $F_{d}$ be the [[Radial sine target]] and let $M_{d,\varepsilon}=A(d+\log(1/\varepsilon))$ be the [[Bounded parameters of a ReLU network|parameter bound]]. There exists a depth-3 [[Rectified linear activation|ReLU]] network with parameters bounded by $M_{d,\varepsilon}$, error in $L^{2}(\gamma^{d})$ at most $\varepsilon$, and width

$$O\!\left(\frac{d^{5/2}\bigl(d+\log(1/\varepsilon)\bigr)}{\varepsilon}\right),$$

with a universal constant in $O$.

```quote
There exist constants $\epsilon_{0}\in(0,1)$, $A\geq 1$, and $d_{1}\geq 1$ such that for every even $d\geq d_{1}$ and every $0<\epsilon\leq\epsilon_{0}$, setting $B_{d,\epsilon}:=A\bigl(d+\log(1/\epsilon)\bigr)$ the function $$F_{d}(x)=\sin\bigl(4\pi\sqrt{d}\,\left\lVert x\right\rVert^{2}\bigr)$$ has the following properties: [...] Every depth-2 ReLU network $\mathcal{N}$ whose parameters are bounded by $B_{d,\epsilon}$ and which satisfies $\left\lVert F_{d}-\mathcal{N}\right\rVert_{L^{2}(\gamma^{d})}\leq\epsilon$ has width $$\Omega\!\left(\frac{2^{d/4}}{\bigl(d+\log(1/\epsilon)\bigr)^{2}}\right).$$ [...] There exists a depth-3 ReLU network $\mathcal{N}$ whose parameters are bounded by $B_{d,\epsilon}$, whose error satisfies $\left\lVert F_{d}-\mathcal{N}\right\rVert_{L^{2}(\gamma^{d})}\leq\epsilon$, and whose width is $$O\!\left(\frac{d^{5/2}\bigl(d+\log(1/\epsilon)\bigr)}{\epsilon}\right).$$
```

## Proof

Corollary 1.4(ii) of [[bortolotto2026depth]], from Theorem 1.3(ii): the source constructs a depth-2 network approximating the squared norm, another approximating the sine, and composes them into a depth-3 network.

## Remarks

- The width is polynomial in $d$ and in $1/\varepsilon$, in contrast with the exponential lower bound of [[A depth-2 ReLU network with bounded parameters needs exponential width for the radial sine target]].
- The parameters are real numbers bounded by $M_{d,\varepsilon}$; the result neither quantizes the weights nor rounds intermediate activations.
