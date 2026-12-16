---
type: result
summary: Any depth-2 ReLU network with parameters bounded by M_{d,ε} approximating the radial sine target in L2 of the Gaussian measure to error ε needs width at least a universal constant times 2^{d/4}/(d+log(1/ε))^2.
rigor: proved
kind: corollary
provenance: published
source: "[[bortolotto2026depth]]"
locator: "Corollary 1.4(i)"
assumes: ["[[Standard Gaussian measure on inputs]]", "[[Radial sine target]]", "[[Bounded parameters of a ReLU network]]", "[[Rectified linear activation]]"]
independent-of: [initialization, objective, algorithm, regime]
quantity: ["[[Approximation error (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Depth separation with bounded precision]]"]
review: draft
---

For every even dimension $d$ above a threshold and every $\varepsilon$ below a small constant, let $F_{d}$ be the [[Radial sine target]] and let $M_{d,\varepsilon}=A(d+\log(1/\varepsilon))$ be the [[Bounded parameters of a ReLU network|parameter bound]]. Every depth-2 [[Rectified linear activation|ReLU]] network whose parameters are bounded by $M_{d,\varepsilon}$ and whose error in $L^{2}(\gamma^{d})$ is at most $\varepsilon$ has width at least

$$\Omega\!\left(\frac{2^{d/4}}{\bigl(d+\log(1/\varepsilon)\bigr)^{2}}\right),$$

with a universal constant in $\Omega$.

```quote
There exist constants $\epsilon_{0}\in(0,1)$, $A\geq 1$, and $d_{1}\geq 1$ such that for every even $d\geq d_{1}$ and every $0<\epsilon\leq\epsilon_{0}$, setting $B_{d,\epsilon}:=A\bigl(d+\log(1/\epsilon)\bigr)$ the function $$F_{d}(x)=\sin\bigl(4\pi\sqrt{d}\,\left\lVert x\right\rVert^{2}\bigr)$$ has the following properties: [...] Every depth-2 ReLU network $\mathcal{N}$ whose parameters are bounded by $B_{d,\epsilon}$ and which satisfies $\left\lVert F_{d}-\mathcal{N}\right\rVert_{L^{2}(\gamma^{d})}\leq\epsilon$ has width $$\Omega\!\left(\frac{2^{d/4}}{\bigl(d+\log(1/\epsilon)\bigr)^{2}}\right).$$ [...] There exists a depth-3 ReLU network $\mathcal{N}$ whose parameters are bounded by $B_{d,\epsilon}$, whose error satisfies $\left\lVert F_{d}-\mathcal{N}\right\rVert_{L^{2}(\gamma^{d})}\leq\epsilon$, and whose width is $$O\!\left(\frac{d^{5/2}\bigl(d+\log(1/\epsilon)\bigr)}{\epsilon}\right).$$
```

## Proof

Corollary 1.4(i) of [[bortolotto2026depth]], proved from Theorem 1.1 by the ridge-function lower bound with the Hermite mass of the radial sine target and the parameter bound on the depth-2 network; the source says the arguments are formalized in Lean 4.

## Remarks

- The lower bound is exponential in the dimension for a fixed accuracy, so a depth-2 network needs exponentially many units while the depth-3 construction of [[A depth-3 ReLU network approximates the radial sine target with polynomial width]] needs only polynomially many.
- The weight bound grows with $d$ and $\log(1/\varepsilon)$, so the statement does not cover depth-2 networks with larger real weights; it also assumes real weights, not quantized weights or activations.
