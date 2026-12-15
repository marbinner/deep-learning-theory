---
type: result
summary: "In the storage problem for the spherical perceptron, the replica-symmetric calculation gives the critical load as a function of the margin, and twice the input dimension at zero margin."
rigor: heuristic
provenance: published
source: "[[malatesta2023high]]"
locator: "Section 2.6, Equations (37), (41) and (42)"
assumes: ["[[Spherical perceptron]]", "[[Storage problem on Gaussian patterns]]", "[[Proportional growth of the sample and the input dimension]]"]
independent-of: [initialization, objective, algorithm]
uses: ["[[Replica method (definition)]]", "[[Replica overlap]]", "[[Replica-symmetric ansatz]]", "[[Critical storage capacity]]"]
quantity: ["[[Critical storage capacity]]"]
models: ["[[Perceptron]]"]
about: ["[[Replica method]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Work under the [[Storage problem on Gaussian patterns|storage problem on Gaussian patterns]], for the [[Spherical perceptron|spherical perceptron]] with weights on the sphere of radius $\sqrt{d}$ and the margin $\kappa \ge 0$ required of every training pattern, in the limit in which $d \to \infty$ with $n/d \to \omega$ fixed ([[Proportional growth of the sample and the input dimension]]). The [[Replica method|replica method]], evaluated with the [[Replica-symmetric ansatz|replica-symmetric ansatz]], gives the [[Critical storage capacity|critical storage capacity]]

$$\omega_{\mathrm{c}}(\kappa) = \frac{1}{\kappa G(\kappa) + (\kappa^{2}+1) \Phi(-\kappa)} ,$$

where $G$ is the standard normal density and $\Phi$ its upper tail. At zero margin this gives $\omega_{\mathrm{c}}(0) = 2$.

```quote
The first term gives the scaling of $\delta q$, the second gives us the critical capacity in terms of the margin [5, 10].

$$\alpha_{c}(\kappa)=\frac{1}{B(\kappa)}=\frac{1}{\kappa G\left(\kappa\right)+\left(\kappa^{2}+1\right)H\left(-\kappa\right)}$$

(41)

Notice that $\alpha_{c}=\frac{1}{B(\kappa)}$ is equivalent to imposing that the divergence $1/\delta q$ in the free entropy (38) is eliminated at the critical capacity (so that it correctly goes to $-\infty$ in that limit). In particular for $\kappa=0$ we get

$$\alpha_{c}(\kappa=0)=2\,,$$

(42)

a results that has been derived rigorously by Cover in 1965 [15].
```

> [!notation]
> - $G$ — the standard normal density, $G(x) = \exp(-x^{2}/2)/\sqrt{2\pi}$; the source writes it `G`.
> - $\Phi$ — the upper tail of the standard normal distribution; the source writes it `H`.

## Derivation

In the source, Section 2: write the Gardner volume of weight vectors that satisfy the margin constraints on every pattern; average its logarithm over the random patterns with the replica trick, which replaces the logarithm by a derivative in the number of replicas at zero; average the replicated volume over the Gaussian patterns, which couples the replicas only through their overlaps $q_{cc'}$; evaluate the resulting integral by a saddle point over the overlap matrix in the limit of large $d$; restrict the saddle point with the replica-symmetric ansatz, which reduces it to the scalars $q$, $\hat q$ and $\hat Q$; and take the limit $q \to 1$, which gives the critical capacity in terms of the margin, equations (37) and (41). The calculation is heuristic: the continuation to zero replicas is assumed, and the saddle point is evaluated under the ansatz rather than proved.

## Remarks

- The source notes that the zero-margin value $\omega_{\mathrm{c}} = 2$ was later derived rigorously by Cover (Section 2.6); the replica calculation is not that proof.
- The source states that the replica-symmetric result is correct for the spherical perceptron with $\kappa \ge 0$, where the solution space is convex, and that for $\kappa < 0$ the space becomes non-convex and the replica-symmetric value is only an upper bound (Section 2.6).
- The same calculation fails for the binary perceptron: its entropy cannot be negative, and the source reports that a one-step replica-symmetry-breaking ansatz is needed for the transition (Section 2.6).