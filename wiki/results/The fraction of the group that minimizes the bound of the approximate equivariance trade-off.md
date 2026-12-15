---
type: result
summary: "Adding the approximation error of an enforced symmetry to its generalization error gives a bound with a unique minimizer in the fraction of the group enforced, which the source computes in closed form."
rigor: proved
kind: theorem
provenance: published
source: "[[petrache2023approximation]]"
locator: "Theorem 6.1 and Appendix A.4"
assumes: ["[[A loss that detects a wrong label and a task that is solvable without noise]]", "[[The transformations act on the inputs with a bounded distortion]]", "[[Bounded loss on one example]]", "[[The class of functions is a class of Lipschitz losses on a bounded interval]]", "[[The input-label space has a controlled covering number]]", "[[The enforced symmetry keeps a fraction of the group]]", "[[Noiseless Lipschitz target function]]", "[[Training set drawn independently from the data distribution]]"]
independent-of: [initialization, algorithm, regime]
about: ["[[Approximate equivariance and sample size]]"]
quantity: ["[[Approximation error]]", "[[Generalization gap (definition)]]"]
models: []
architectures: []
review: draft
---

Under the assumptions of the two theorems above, and with the losses of the class taking values in an interval of half-width $\mathrm{loss}$, the performance error of a class that enforces a symmetry keeping a $\sigma_{\mathrm{sym}}$ fraction of the group obeys, with probability at least $1 - \delta$,

$$\mathrm{Perf} \lesssim n^{-1/2}\sqrt{\mathrm{loss} \log(2/\delta)} + 2 \varepsilon_{\mathrm{eq}} + \bigl(\mathrm{bal}\, \sigma_{\mathrm{sym}}^{1/\mathsf{ddim}(G)} - \varepsilon_{\mathrm{eq}}\bigr)_+^2 + \begin{cases} \mathrm{est}_1 (n \sigma_{\mathrm{sym}})^{-1/2} & \text{if } n \sigma_{\mathrm{sym}} \ge \mathrm{cut}, \\ \mathrm{est}_2 (n \sigma_{\mathrm{sym}})^{-1/d_0} & \text{otherwise,} \end{cases}$$

for constants $\mathrm{bal}$, $\mathrm{est}_1$, $\mathrm{est}_2$ and $\mathrm{cut}$ that depend only on the dimension of the orbit space $d_0$, on the diameter $D$ of the input–label space over the size of the group, and on the group alone: the source names them as depending only on $d_0$, on $(2LD)^d/|G|$ and on $\delta_G$. At $\varepsilon_{\mathrm{eq}} = 0$ the right-hand side is of the form $\mathrm{bal}\, \sigma_{\mathrm{sym}}^{\mathrm{pow}} + \mathrm{est}\, \sigma_{\mathrm{sym}}^{-\mathrm{pow}'}$ in each of the two cases, which has the unique minimizer

$$\sigma_{\mathrm{sym}}^\star = \Bigl(\tfrac{\mathrm{pow}'}{\mathrm{pow}}\, \tfrac{\mathrm{est}}{\mathrm{bal}}\Bigr)^{1/(\mathrm{pow} + \mathrm{pow}')},$$

with $\mathrm{pow} = 1/\mathsf{ddim}(G)$ and $\mathrm{pow}' = 1/2$ in the first case and $\mathrm{pow}' = 1/d_0$ in the second. The source computes this minimizer in Appendix A.4 and writes it in closed form; in the first branch its printed formula carries the factor $n^{-\mathsf{ddim}(G)/(\mathsf{ddim}(G) + 2)}$, so the fraction of the group the bound of Theorem 6.1 prefers *falls* with the sample size, and the source never claims that the optimum rises with $n$. The two terms balance at that fraction: the bias of the enforced symmetry and its estimation error trade off there, and the source reads the existence of the minimum as making precise the intuition that the best model is the one whose symmetries align with those of the data.

```quote
Under the assumptions of Theorems 4.4 and 5.2, we have that, assuming all the function classes are restricted to functions with values in $[-M,M]$, then there exist values $C_{1},C_{2},C_{3}>$ depending only on $d_{0},(2LD)^{d}/|G|,\delta_{G}$ and $C=C_{G}L^{\prime}(1+\mathsf{Lip}(y^{*}))$ such that with probability at least $1-\delta$, [...] If we fix $\epsilon=0$ and we optimize over $\lambda\in(0,1]$ in the above bound, we find a unique minimum $\lambda^{*}$ for the error bound, specifying the optimum size of $\mathsf{Stab}_{\epsilon}$ for the corresponding case (see the Appendix for more details). This validates the intuition stated at the onset that for the best model its symmetries must align with that of the data.
```

> [!notation]
> - $\mathrm{loss}$ — the half-width of the interval the losses take; the source writes it with the letter the wiki reserves for a bound on loss values.
> - $\delta$ — the failure probability of the bound.
> - $\varepsilon_{\mathrm{eq}}$ — the equivariance error the enforced symmetry allows, written by the source with the plain epsilon of its own notation.
> - $\sigma_{\mathrm{sym}}$ — the fraction of the group the enforced symmetry keeps, written $\lambda$ by the source.
> - $\sigma_{\mathrm{sym}}^\star$ — the minimizer of the bound at $\varepsilon_{\mathrm{eq}} = 0$, written $\lambda^\star$ by the source.
> - $G$ — the set of transformations of the inputs and of the labels; a group when $\varepsilon_{\mathrm{eq}} = 0$, and in general not.
> - $\mathsf{ddim}(G)$ — the doubling dimension of the group, which is its topological dimension for a compact Lie group.
> - $d_0$ — the dimension of the space of orbit representatives of $\mathrm{Stab}_{\varepsilon_{\mathrm{eq}}}$: the dimension of $\mathcal{Z}$ less the dimension of the group.
> - $\mathrm{bal}$ — the constant of the approximation term: the isodiametric constant of the group, times the distortion of its action, times one plus the Lipschitz constant of the target.
> - $\mathrm{est}$ — a constant of the generalization term: $\mathrm{est}_1$ or $\mathrm{est}_2$ according to the branch, computed by the source from the covering numbers of the input space and of the group.
> - $\mathrm{est}_1, \mathrm{est}_2$ — the two constants above, one per branch.
> - $\mathrm{cut}$ — the threshold on the product $n \sigma_{\mathrm{sym}}$ that decides which branch of the bound holds.
> - $\mathrm{pow}, \mathrm{pow}'$ — the exponents of the balance: the power of the approximation term in $\sigma_{\mathrm{sym}}$, and the power of the generalization term.
> - $\mathrm{Perf}$ — the performance error of the class: the generalization error plus the approximation error.
> - $D$ — the diameter of the input–label space $\mathcal{Z}$, the space the covering numbers of the source's estimates are taken on.

## Proof

[[petrache2023approximation]], Theorem 6.1, which adds Theorem 4.4 and Theorem 5.2; the minimizer is computed in Appendix A.4 of the source, by minimizing a sum of a positive power and a negative power of $\sigma_{\mathrm{sym}}$ over $(0, 1]$.

## Remarks

- The optimum is the optimum of a bound, not of the risk. The source says of its bounds that they are uninformative as the enforced symmetry tends to zero for a continuous group, and lists tighter data-dependent bounds and model-specific bounds as the way to make the optimum interpretable for a task.
- The statement is about a class of predictors and the empirical risk minimizer over it, not about a trained network: no optimizer, no trajectory and no architecture enters.
- The two terms of the sum are not on the same footing: the first is a worst-case generalization error over the whole class and the second a population-level minimum over it.
- The source reads the existence of the optimum in the sample size as validating the intuition that the best model is the one whose symmetry aligns with that of the data; what it measures is the fraction of the group a bound prefers at a given sample size, not the sample size at which the bias of a fixed model overtakes its variance. The source nowhere states a direction of the movement of the optimum with $n$; the closed form it prints in Appendix A.4 carries a negative power of $n$ in the first branch.