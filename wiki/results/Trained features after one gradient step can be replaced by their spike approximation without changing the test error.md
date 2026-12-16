---
type: result
summary: For a one-step first-layer update with step size a power of the sample size, replacing the trained feature matrix by its untrained part plus degree spikes does not change the limiting test error.
rigor: proved
kind: theorem
provenance: published
source: "[[moniri2023theory]]"
locator: "Theorem 4.2"
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
assumes: ["[[Proportional growth of samples, input dimension and width]]", "[[Isotropic Gaussian covariates]]", "[[Squared loss]]", "[[Single-index teacher with a Hermite expansion]]", "[[Gaussian label noise]]", "[[Smooth activation with zero Gaussian mean and bounded derivatives]]", "[[First-layer weights on the unit sphere and Gaussian output weights]]", "[[Two-step training one step on the first layer then the output layer]]"]
quantity: ["[[Population risk]]"]
uses: ["[[One gradient step adds a spike per degree to the feature matrix]]"]
about: ["[[Gaussian equivalence after feature learning]]"]
review: draft
---

In the proportional regime, with isotropic Gaussian inputs, a $\Theta(1)$-Lipschitz single-index teacher with a Hermite expansion and Gaussian label noise, a smooth zero-mean activation whose Hermite coefficients have first coefficient nonzero and decay as in the source's conditions, uniform-sphere first-layer weights and Gaussian output weights, and squared loss, take one first-layer gradient step of size $\eta \asymp n^{\alpha}$ with $\frac{\ell-1}{2\ell} < \alpha < \frac{\ell}{2\ell+2}$ for some integer $\ell \ge 1$, followed by ridge regression on a disjoint half of the samples with any fixed penalty $\lambda > 0$. If the test errors of ridge regression on the true trained feature matrix and on the spike approximation of [[One gradient step adds a spike per degree to the feature matrix]] both converge in probability, then their limits are equal. The source proves the corresponding training-loss equivalence in Theorem 4.1 and uses it, together with the Gaussian equivalence property for the untrained features only, to compute the limiting test error.

```quote
Let $\eta\asymp n^{\alpha}$ with $\frac{\ell-1}{2\ell}<\alpha<\frac{\ell}{2\ell+2}$ for some $\ell\in\mathbb{N}$, and $\mathbf{F}_{\ell}$ be defined as in equation 4.
If Conditions 2.1-2.4 hold, then
for any $\lambda>0$,
if ${\mathcal{L}}_{\textnormal{te}}(\hat{\bm{a}}(\mathbf{F}))\to_{P}{\mathcal{L}}_{\mathbf{F}}$ and
${\mathcal{L}}_{\textnormal{te}}(\hat{\bm{a}}(\mathbf{F}_{\ell}))\to_{P}{\mathcal{L}}_{\mathbf{F}_{\ell}}$, we have ${\mathcal{L}}_{\mathbf{F}}={\mathcal{L}}_{\mathbf{F}_{\ell}}$.
```

## Remarks

- The source says the Gaussian equivalence property fails when the weight matrix is updated with a large gradient descent step, which is why the theorem replaces the trained features by the spike approximation and applies Gaussian equivalence only to the untrained part (Section 4.1).
- The single-index teacher's direction is drawn from a Gaussian in Condition 2.2; by rotational invariance of the Gaussian input this is equivalent to fixing a unit direction, which is how the linked condition states it.
- The source writes the width as `N`; this note writes $m$.
