---
type: result
summary: "Linearizing the cavity recursion about the paramagnetic fixed point of the Viana-Bray model on an Erdős–Rényi graph gives the spin-glass threshold atanh(1/sqrt(c))."
rigor: heuristic
provenance: published
source: "[[zdeborova2016statistical]]"
locator: "Section III.3, Eqs. (79)–(84)"
assumes: ["[[Sparse Viana-Bray spin glass]]"]
independent-of: [target, architecture, initialization, objective, algorithm]
shows: []
quantity: ["[[Spin-glass transition inverse temperature]]"]
uses: ["[[Cavity message]]", "[[Spin-glass transition inverse temperature]]"]
models: []
architectures: []
review: draft
---

Consider the [[Sparse Viana-Bray spin glass|Viana-Bray Ising spin glass]] on a sparse Erdős–Rényi graph with average degree $c$ at inverse temperature $\beta$. The cavity equations for the effective cavity fields $u_{i\to j}$ have a paramagnetic fixed point with $u_{i\to j}=0$. Linearizing the cavity recursion about this fixed point shows that a perturbation grows when $c\tanh^{2}\beta>1$, so the [[Spin-glass transition inverse temperature|spin-glass transition inverse temperature]] of the model is

$$\beta_{c}^{\mathrm{ER}}=\operatorname{atanh}\!\left(\frac{1}{\sqrt{c}}\right).$$

For $\beta<\beta_{c}^{\mathrm{ER}}$ the paramagnetic belief-propagation fixed point is stable and describes the model; for $\beta>\beta_{c}^{\mathrm{ER}}$ the Bethe approximation fails and replica symmetry breaking is required. On a random regular graph of degree $c$, the same linearization with branching factor $c-1$ gives $\beta_{c}^{\mathrm{reg}}=\operatorname{atanh}(1/\sqrt{c-1})$.

```quote
To check whether or not the susceptibility
defined in eq. (80) diverges, one should thus simply
analyze the square of the derivative of the belief propagation equations,
as we have done in eq. (79). The conclusion is that the
critical temperature is given by the condition that a
perturbation would grow, so that

$$\beta^{\rm ER}_{c}={\rm atanh}{\left(\frac{1}{\sqrt{c}}\right)}\,.$$

(83)

Given the branching ratio is $c-1$ for a random regular graph, we get
in this case:

$$\beta^{\rm reg}_{c}={\rm atanh}{\left(\frac{1}{\sqrt{c-1}}\right)}\,.$$
```

> [!notation]
> - $u_{i\to j}$ — the effective cavity field sent from spin $i$ to spin $j$, the source's $u^{i\to j}$.
> - $\operatorname{atanh}$ — the inverse hyperbolic tangent.
> - $c$ — the average degree of the Erdős–Rényi random graph.
> - $\beta$ — the inverse temperature of the spin glass.

## Derivation

Thouless linearizes the belief-propagation recursion for the Viana-Bray model about the paramagnetic fixed point $u=0$, as presented by the source, and finds that the mean-square perturbation on the next generation is multiplied by $c\tanh^{2}\beta$ (Section III.3, Eqs. (72)–(79)). The threshold is therefore $c\tanh^{2}\beta=1$, which gives the displayed formula; the same analysis with branching factor $c-1$ gives the regular-graph formula (Eq. (84)). This is a stability analysis of the belief-propagation fixed point, presented by the source as a physical derivation rather than a rigorous theorem about the phase transition.

## Remarks

- The order parameter of the spin glass is zero in the paramagnetic phase and becomes non-zero at the transition; the source reviews the relation between the belief-propagation instability and the phase diagram of the model in Section III.3.
- The source stresses that the cavity calculation is exact on a tree and that on a sparse random graph it is expected to describe a pure thermodynamic state; locally tree-like graphs have loops of length logarithmic in the system size (Section III.1). The result is the threshold predicted by this approximation.
- The transition is for the randomly quenched ensemble; the review also studies the planted spin glass and its ferromagnetic transition in Section II and Section III.4.
