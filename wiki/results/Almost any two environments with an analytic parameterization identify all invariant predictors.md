---
type: result
summary: "With finite input and label spaces and an analytic environment parameterization, almost any two training environments identify all invariant predictors; scalar-variant equality holds for every positive-measure parameter set."
rigor: proved
kind: proposition
provenance: published
source: "[[kamath2021invariant]]"
locator: "Proposition 8"
assumes: ["[[Finite input and label spaces]]", "[[Analytic parameterization of a family of environments]]", "[[The label space is a subset of the real numbers]]", "[[The loss is squared or logistic]]"]
uses: ["[[Invariant predictor]]"]
about: ["[[Environments needed to identify an invariant rule]]", "[[Out-of-distribution generalization]]"]
models: []
independent-of: [architecture, initialization, algorithm, regime]
review: draft
---

Under the finite input and label spaces of [[Finite input and label spaces]], let $\Pi$ be an analytic parameterization of a family of environments over a connected open parameter set $\Lambda$, as in [[Analytic parameterization of a family of environments]]. Under Setting A (either the squared loss or the logistic loss), let $\Lambda_{\mathrm{tr}} \subseteq \Lambda$ index a set of training environments. Then:

- for almost all $\Lambda_{\mathrm{tr}}$ with $|\Lambda_{\mathrm{tr}}| \ge 2$, the set of [[Invariant predictor|invariant predictors]] of the training environments $\Pi(\Lambda_{\mathrm{tr}})$ equals that of all environments $\Pi(\Lambda)$;
- for every $\Lambda_{\mathrm{tr}}$ with non-zero Lebesgue measure, the stationary predictors of the scalar variant of invariant risk minimization on $\Pi(\Lambda_{\mathrm{tr}})$ equal those on $\Pi(\Lambda)$.

```quote
Let $\Theta_{\mathrm{tr}}\subseteq\Theta\subseteq\mathbb{R}^{d}$, where $\Theta$ is a connected, open set. Suppose $\Pi:\Theta\to\Delta_{\mathcal{X}\times\mathcal{Y}}$ is analytic, $\mathcal{X}$ and $\mathcal{Y}$ are finite and $\mathcal{E}_{\mathrm{tr}}=\Pi(\Theta_{\mathrm{tr}})$. Then, under Setting A,

(i)

For almost all $\Theta_{\mathrm{tr}}$ with $|\Theta_{\mathrm{tr}}|\geq 2$: $\mathcal{I}(\mathcal{E}_{\mathrm{tr}})=\mathcal{I}(\mathcal{E}_{\Pi})$.

(ii)

For all $\Theta_{\mathrm{tr}}$ with non-zero Lebesgue measure: $\mathcal{I}_{\mathcal{S}}(\mathcal{E}_{\mathrm{tr}})=\mathcal{I}_{\mathcal{S}}(\mathcal{E}_{\Pi})$.
```

> [!notation]
> - $\Lambda_{\mathrm{tr}}$ — the subset of the parameter set indexing the training environments.

## Proof

The source proves the statement in Appendix E. Analytic functions that vanish on a set of non-zero Lebesgue measure vanish everywhere; because the input space is finite, the set of representations is finite, and almost every pair of distinct parameters suffices for part (i), while part (ii) is proved for parameter sets of non-zero Lebesgue measure. The proof uses the fact that conditional expectations and the scalar gradient are analytic in the parameter (stated after Proposition 8), together with Fact 10 of the source for the zero-set step.

## Remarks

- The source's result is stated for finite $\mathcal{X}$ and $\mathcal{Y}$. The paper states an extension to infinite measurable input spaces under a technical analyticity condition, but then part (i) also requires the training parameter set to have positive measure (Appendix E).
- The source notes that the two-bit environments of Section 3 have analytic parameterizations, so the result applies to them and recovers the conclusion of Proposition 5 for almost all pairs of distinct environments.
- The result is about the set of invariant predictors, not about which invariant predictor minimizes a risk, and not about finite samples; on finite samples the source notes that the exactly invariant set can be empty (Section 6).
