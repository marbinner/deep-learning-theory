---
type: result
summary: For a single threshold unit fitting random labels on Gaussian inputs in the high-dimensional limit, the ground state energy of its spin-glass model determines the Rademacher complexity exactly.
rigor: heuristic
provenance: published
source: "[[abbara2020rademacher]]"
locator: "Equation (15), Section 4.2"
models: ["[[Perceptron]]"]
assumes: ["[[Binary labels in plus or minus one]]", "[[Isotropic Gaussian covariates]]", "[[Proportional asymptotics]]"]
about: ["[[Statistical mechanics of learning]]"]
review: draft
---

Let $\mathfrak{R}_m(\mathcal{F})$ be the Rademacher complexity of the hypothesis class $\mathcal{F}$ of a single threshold unit $x \mapsto \varphi(w^\top x/\sqrt{d})$ with weights $w \in \mathbb{R}^d$ and an activation $\varphi$ taking values in $\{\pm 1\}$, evaluated on $m$ random labels of $m$ standard Gaussian inputs in $\mathbb{R}^d$, and let $e_{\mathrm{gs}}$ be the ground state energy per dimension of the spin-glass model of the same learner at zero temperature, with the random labels in the role of the disorder. Take [[Proportional asymptotics]]: $d, m \to \infty$ with $m/d \to \psi_2$. Then the two are related exactly:

$$e_{\mathrm{gs}} = \frac{\psi_2}{2}\left[1 - \mathfrak{R}_m(\mathcal{F})\right].$$

Below the Gardner capacity $\alpha_c$ — the largest number of random labels per dimension a single threshold unit can fit, written `\alpha_{c}` in the source, equal to $2$ for the threshold unit — the ground state energy vanishes and the Rademacher complexity equals one; above it, the replica computation of $e_{\mathrm{gs}}$ gives $\mathfrak{R}_m(\mathcal{F}) \approx \Theta(\sqrt{\alpha_c/\psi_2})$, so the replica method computes the Rademacher complexity instead of bounding it.

```quote
Taking the zero temperature limit, i.e. $\beta\to\infty$, in the above equation, we finally obtain the ground-state energy $e_{\rm gs}$, a quantity commonly used in physics. Interestingly, we recognize the definition of the Rademacher complexity $\mathfrak{R}_{m}(\mathcal{F})$ [...] where random labels y play the role of the Rademacher variable
```

> [!notation]
> - $\mathfrak{R}_m(\mathcal{F})$ — the Rademacher complexity of the hypothesis class $\mathcal{F}$ on $m$ samples; the source writes it as `\mathfrak{R}_{m}`.
> - $e_{\mathrm{gs}}$ — the ground state energy per input dimension of the spin-glass model of the learner at zero temperature; the source writes it as `e_{\rm gs}`.
> - $c$ — the subscript that names the Gardner capacity on $\alpha_c$: $\alpha_c$ is the largest number of samples per input dimension that a single threshold unit can fit, equal to $2$ for this one; the source writes it as `\alpha_{c}`.

## Remarks

- The identity is exact; what is heuristic is its use: the value of $e_{\mathrm{gs}}$ above the Gardner capacity is computed by the replica method, which the source itself calls heuristic, and the computed values are compared with simulations of the model.
- The identity is stated for the models of the source — a single threshold unit (spherical or binary) on Gaussian inputs, where the ground state energy is a replica quantity; the reading of other classical replica results as Rademacher bounds is argued through examples, not proved in general (Section 6 of the source).
- The link runs both ways: since the Rademacher complexity of a bounded class scales as $\alpha^{-1/2}$ at large $\alpha$, the source reads this as a constraint on the ground state energies of some full-replica-symmetry-breaking models (Section 5.3).
- The paper's symbols: `\textbf{x}` and `\textbf{w}` for the input and the weights, and `\varphi` for the activation; this note writes them as $x$, $w$ and $\varphi$, the wiki's symbols.