---
type: result
summary: "A family with several invariant predictors including $f_1$, $f_2$ and the zero predictor $f_0$, almost any two training environments identify the invariant set, yet between $f_1$ and $f_2$ lower training loss can mean worse worst-case risk."
rigor: proved
kind: proposition
provenance: published
source: "[[kamath2021invariant]]"
locator: "Proposition 6 and Section 4"
assumes: ["[[The loss is squared or logistic]]", "[[The label space is a subset of the real numbers]]"]
uses: ["[[Invariant predictor]]"]
about: ["[[Out-of-distribution generalization]]", "[[Environments needed to identify an invariant rule]]"]
independent-of: [architecture, initialization, algorithm, regime]
models: []
architectures: []
review: draft
---

Consider the environments over the finite input space $\mathcal{X} = \{-1, 0, 1\}^3$ and labels $\mathcal{Y} = \{-1, 1\}$ of Section 4 of [[kamath2021invariant]], indexed by a parameter $\tau_e \in (-1/6, 1/3)$ for each environment $e$. Under [[The loss is squared or logistic]] and [[The label space is a subset of the real numbers]], the conditional expectation of the label given the first coordinate is $0.3 x_1$ and given the second is $0.3 x_2$ in every environment. For the squared loss, the predictors $f_1(x) = 0.3 x_1$ and $f_2(x) = 0.3 x_2$ are both [[Invariant predictor|invariant predictors]]. Let $\mathcal{I}(\mathcal{E})$ denote the set of invariant predictors of an environment set $\mathcal{E}$, as in [[Invariant predictor]]. Then:

- for Lebesgue-almost all sets $\mathcal{E}_{\mathrm{tr}} \subseteq \mathcal{E}$ of at least two training environments, $\mathcal{I}(\mathcal{E}_{\mathrm{tr}}) = \mathcal{I}(\mathcal{E})$;
- every predictor in $\mathcal{I}(\mathcal{E})$ depends on at most one of $x_1$ and $x_2$.

For the squared loss, the risk of the two predictors in every environment $e$ is

$$R^e(f_1) = 0.47, \qquad R^e(f_2) = 0.47 + 0.09\,\tau_e,$$

so if every training environment has $\tau_e < 0$, invariant risk minimization prefers $f_2$ on the training environments, while $f_1$ has the smaller worst-case risk over all environments in $\mathcal{E}$ of the two; the source states this comparison between $f_1$ and $f_2$, and the zero predictor $f_0$ of this note has the same worst-case risk as $f_2$ ($0.5$), so $f_1$ is not the unique minimizer of the worst-case risk over all invariant predictors in $\mathcal{I}(\mathcal{E})$.

```quote
In Setting A, for $\mathcal{E}$ as above, it holds for Lebesgue-almost all $\mathcal{E}_{\mathrm{tr}}\subseteq\mathcal{E}$ with $|\mathcal{E}_{\mathrm{tr}}|\geq 2$ that
$\mathcal{I}(\mathcal{E})=\mathcal{I}(\mathcal{E}_{\mathrm{tr}})$.
Moreover, any $f\in\mathcal{I}(\mathcal{E})$ depends on at most one of $x_{1}$ or $x_{2}$.
[...]
Focusing on the case of $\ell_{\mathrm{sq}}$, the loss of the predictors can be seen to be77
7

This calculation does not need the specific form of $g_{\theta}$., for any $e\in\mathcal{E}$,

$$\mathcal{L}_{e}(f_{1})=0.47\quad\text{ and }\quad\mathcal{L}_{e}(f_{2})=0.47+0.09\cdot\theta_{e}$$

Thus, if $\mathcal{E}_{\mathrm{tr}}$ only contains environments $e$ corresponding to $\theta_{e}<0$, we will have that $\mathcal{L}_{e}(f_{2})<\mathcal{L}_{e}(f_{1})$ for all $e\in\mathcal{E}_{\mathrm{tr}}$, and yet the invariant predictor that minimizes $\sup_{e\in\mathcal{E}}\mathcal{L}_{e}(\cdot)$ is $f_{1}$.
```

> [!notation]
> - $\tau_e$ — the parameter of the environment family of Section 4 of the source that indexes environment $e$; the source writes it $\theta_e$.
> - $\mathcal{I}(\mathcal{E})$ — the set of predictors that are invariant over a set of environments $\mathcal{E}$; the source writes it $\mathcal{I}(\mathcal{E})$.
> - $f_1$, $f_2$ — the two predictors $f_1(x) = 0.3 x_1$ and $f_2(x) = 0.3 x_2$ of the source's Section 4.
> - $f_0$ — the identically zero predictor, $f_0(x) = 0$, of the source's Section 4.

## Proof

The source proves Proposition 6 in Appendix D by enumerating the non-empty subsets $S$ of $\{-1, 0, 1\}^2$, the values of $(X_1, X_2)$, whose conditional expectation of the label does not depend on the parameter $\tau_e$, using the analyticity result of its Proposition 8 for the equality of the invariant-predictor sets. The loss of $f_1$ and $f_2$ is given in Section 4 without derivation: the source states the values of $R^e(f_1)$ and $R^e(f_2)$ and notes that the calculation does not need the specific form of the source's function $g_{\theta_e}$.

## Remarks

- The source writes the environment parameter as `\theta_e` and the risks as `\mathcal{L}_e`; this note writes them $\tau_e$ and $R^e$.
- The environment family is fixed by Section 4 of the source, which gives the marginal law of the first two coordinates and the conditional expectation of the label through an explicit function $g_{\theta_e}$; this note does not repeat that function and refers to the source's construction.
- The source states the loss formula for the squared loss although Proposition 6 is stated under Setting A, where the loss may also be logistic. The comparison of $f_1$ and $f_2$ by worst-case risk is made for the squared loss.
- The statement shows that even the exact invariant risk minimization problem, which selects among invariant predictors by their training risk, can prefer a predictor with a worse worst-case risk over all environments, because the risk of an invariant predictor need not be invariant across environments.
- On [[Environments needed to identify an invariant rule]]: the open problem asks how many training environments identify a shared nonlinear predictor; in this family of finite input and label spaces, constructed in Section 4 of the source and read under [[The loss is squared or logistic]] and [[The label space is a subset of the real numbers]], Proposition 6 shows that Lebesgue-almost all training sets $\mathcal{E}_{\mathrm{tr}}$ of at least two environments identify the whole invariant set $\mathcal{I}(\mathcal{E})$, so two population environments can suffice to identify the invariant-predictor set here. The open-problem page does not model sparse mechanism changes and reads this source as not answering the question; this remark reads the result as a special case of identifying the invariant-predictor set, one of the two goals the page's "What a solution would have to show" names, and this reading is this note's own, not a statement of the source.
