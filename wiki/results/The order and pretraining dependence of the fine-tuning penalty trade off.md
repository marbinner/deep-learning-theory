---
type: result
kind: proposition
summary: For the fine-tuning penalty of the diagonal linear network, the order lies in [1,2], the pretraining dependence lies in [-1,0], and their sum lies in [1,2] across all initialization scales.
rigor: proved
provenance: published
source: "[[anguita2026theory]]"
locator: "Proposition 5.1, Section 5.1"
assumes: ["[[Diagonal linear network (definition)]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Convergence to a global minimum that fits the data]]", "[[Rebalanced pretraining initialization with a readout scale]]"]
independent-of: [data, target, regime]
shows: ["[[Implicit bias]]"]
quantity: ["[[Order of an implicit penalty]]", "[[Pretraining dependence of an implicit penalty]]"]
models: ["[[Diagonal linear network]]"]
review: draft
---

In the setting of [[The fine-tuning interpolant minimizes a penalty set by the pretrained predictor and initialization scales]], let $\operatorname{ord}$ be the [[Order of an implicit penalty|order]] of the coordinate penalty of the fine-tuning solution at a coefficient $\hat\beta_{\mathrm{FT},j}$, and let $\operatorname{PD}$ be its [[Pretraining dependence of an implicit penalty|pretraining dependence]] at the corresponding pretrained coefficient $\hat\beta_{\mathrm{PT},j}$. Across the full spectrum of coordinatewise initialization scales $c_{\mathrm{PT},j}$, $\kappa_{\mathrm{PT},j}$ and the readout scale $\gamma_{\mathrm{FT}}$,

$$\operatorname{ord} \in [1, 2], \qquad \operatorname{PD} \in [-1, 0], \qquad \operatorname{ord} + \operatorname{PD} \in [1, 2] .$$

```quote
#### Proposition 5.1 .

Across the full spectrum of initialization,
$\ell\text{-order}\in[1,2],\,\text{PD}\in[-1,0],\,\ell\text{-order}+\text{PD}\in[1,2].$

#### Proof.

We derive these ranges in Appendix B.2. They extend a finding from Lippl & Lindsey (2024) who found that $\ell\text{-order}+\text{PD}=1$ for $c_{PT}\to 0,\lambda_{PT},\gamma_{FT}=0$.
```

## Proof

In [[anguita2026theory]], Appendix B.2 derives closed forms for both exponents from the penalty of Theorem 4.1 and bounds them. The proof states that these ranges extend the finding of [[lippl2024inductive]] that the sum equals $1$ in the limit of infinitesimal pretraining weights with $\kappa_{\mathrm{PT},j} = 0$ and $\gamma_{\mathrm{FT}} = 0$.

## Remarks

- The inequality ties the two properties together: a smaller order, closer to the sparse $\ell_1$ end, leaves less room for dependence on the pretrained coefficient, and a stronger inverse dependence on pretraining pulls the penalty towards the $\ell_2$ end.
- The source uses these two exponents to describe four fine-tuning regimes: a pretraining-independent rich regime, a pretraining-dependent lazy regime, a pretraining-independent lazy regime, and an intermediate pretraining-dependent rich regime ([[anguita2026theory]], Section 5.2).
