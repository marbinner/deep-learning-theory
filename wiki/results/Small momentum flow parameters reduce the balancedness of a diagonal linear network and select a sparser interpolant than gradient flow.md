---
type: result
summary: When balancedness stays positive under momentum gradient flow, its limit is smaller than its initial value and the limit is sparser than gradient flow's; small enough tau keeps it positive.
rigor: proved
kind: corollary
provenance: published
source: "[[papazov2024leveraging]]"
locator: "Corollary 2 and Proposition 3"
assumes: ["[[Diagonal linear network (definition)]]", "[[Squared loss]]", "[[More parameters than samples]]", "[[Momentum gradient flow]]", "[[Zero initial speed of momentum gradient flow]]", "[[Bounded trajectory of momentum gradient flow]]", "[[Nonzero asymptotic balancedness]]", "[[Infinite training time]]"]
independent-of: []
uses: ["[[Hyperbolic entropy]]", "[[Balancedness of a diagonal linear network]]", "[[Momentum gradient flow on a diagonal linear network selects the hyperbolic-entropy projection at its asymptotic balancedness]]"]
shows: ["[[Implicit bias]]"]
about: ["[[Implicit bias of gradient descent]]", "[[Implicit bias of momentum]]"]
models: ["[[Diagonal linear network]]"]
architectures: []
review: draft
---

Under the setting and assumptions of [[Momentum gradient flow on a diagonal linear network selects the hyperbolic-entropy projection at its asymptotic balancedness]] (diagonal linear network in the factorization $c = a \odot q$, squared loss, $n < d$, zero initial speed, bounded trajectory, nonzero asymptotic balancedness), suppose the balancedness $\Delta_t = |a_t^2 - q_t^2| = |w_{+,t} \odot w_{-,t}|$ stays strictly positive throughout training, where $w_\pm = a \pm q$. Then for $\tau > 0$ the perturbed initialization satisfies $|\tilde{c}_0| < \alpha^2$ and

$$\Delta_\infty = \Delta_0 \odot \exp\!\left(-\tau \int_0^\infty \left(\left(\frac{\dot{w}_{+,t}}{w_{+,t}}\right)^2 + \left(\frac{\dot{w}_{-,t}}{w_{-,t}}\right)^2\right) \mathrm{d}t\right) < \Delta_0 .$$

Moreover, the balancedness never vanishes when

$$\tau \le \frac{n}{\lVert y \rVert_2^2} \left(\min_{1 \le j \le d} \Delta_{0,j}\right) .$$

The source states that the coordinatewise decrease $\Delta_\infty < \Delta_0$ "translates into a solution with better sparsity properties than the gradient flow interpolator".

```quote
#### Corollary 2 .

For $\lambda>0$, if the balancedness ${\Delta}_{t}$ remains strictly positive during training (i.e. $\Delta_{t}\neq 0$ for $t\in[0,+\infty]$), then the perturbed initialisation satisfies $|\tilde{{\theta}}_{0}|<\alpha^{2}$ and

$\displaystyle{\Delta}_{\infty}$
$\displaystyle={\Delta}_{0}\odot\exp\Big(-\lambda\int_{0}^{\infty}\Big(\frac{\dot{w}_{+,t}}{w_{+,t}}\Big)^{2}+\Big(\frac{\dot{w}_{-,t}}{w_{-,t}}\Big)^{2}\mathrm{d}t\Big).$

Importantly, ${\Delta}_{\infty}<{\Delta}_{0}$.
[...]
#### Proposition 3 .

For $\lambda\leq\frac{n}{\|y\|_{2}^{2}}\cdot(\min_{i\leq d}{\Delta}_{0,i})$, the balancedness ${\Delta}_{t}$ never vanishes: ${\Delta}_{t}\neq 0,\ \forall t\in[0,+\infty]$.
```

> [!notation]
> - $\alpha$ — the initial scale $\max(\lVert a_0 \rVert_\infty, \lVert q_0 \rVert_\infty)$.
> - $\tilde{c}_0$ — the perturbed initialization of [[Momentum gradient flow on a diagonal linear network selects the hyperbolic-entropy projection at its asymptotic balancedness]].

## Proof

Corollary 2 is proved in Section C.4 of [[papazov2024leveraging]] by keeping track of the signs of $w_{\pm,t}$ when the balancedness never vanishes; Proposition 3 is proved in Appendix E.

## Remarks

- The source notes that its bound in Proposition 3 is loose: experimentally the balancedness stays positive for much larger $\tau$, and the empirically optimal value of the flow parameter (about the smallest $\Delta_\infty$) is where the balancedness hits zero, outside Corollary 2 ([[papazov2024leveraging]], Section 3.3).
- The comparison with gradient flow here is through the scale $\Delta_\infty < \Delta_0$ of the hyperbolic entropy, which the source says yields better sparsity guarantees. The source explicitly states that because $\Delta_\infty$ depends on the trajectory, it cannot in general compare the two recovered interpolators directly.
