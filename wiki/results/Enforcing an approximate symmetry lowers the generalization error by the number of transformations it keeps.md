---
type: result
summary: "Under an approximate or partial symmetry, the generalization error of a hypothesis class is bounded by the symmetry defect plus a term that falls with the sample size and with the number of transformations the symmetry keeps."
rigor: proved
kind: theorem
provenance: published
source: "[[petrache2023approximation]]"
locator: "Theorem 4.4"
assumes: ["[[Bounded loss on one example]]", "[[The transformations act on the inputs with a bounded distortion]]", "[[The class of functions is a class of Lipschitz losses on a bounded interval]]", "[[The input-label space has a controlled covering number]]", "[[The enforced symmetry keeps a fraction of the group]]", "[[Training set drawn independently from the data distribution]]"]
independent-of: [target, initialization, algorithm, regime]
about: ["[[Approximate equivariance and sample size]]"]
quantity: ["[[Generalization gap (definition)]]"]
models: []
architectures: []
review: draft
---

Let a set of transformations, not necessarily a group, act on the space $\mathcal{Z}$ of input–label pairs, let $\mathcal{F}$ be the function class and let $\mathrm{Stab}_{\varepsilon_{\mathrm{eq}}}$ be the transformations whose equivariance error on every function of $\mathcal{F}$ is at most $\varepsilon_{\mathrm{eq}}$, the losses of $\mathcal{F}$ taking values in an interval of half-width $\mathrm{loss}$. Suppose the covering number of $\mathrm{Stab}_{\varepsilon_{\mathrm{eq}}}$ obeys the covering bound (4.7) of the source, and that the two distortion conditions of Corollary 4.3 hold for a finite constant. Then with probability at least $1 - \delta$ over $n$ i.i.d. draws from any data distribution $\mathcal{D}$,

$$\mathrm{Gen}(\mathcal{F}, \{Z_i\}_{i=1}^n, \mathcal{D}) \lesssim n^{-1/2}\sqrt{\mathrm{loss} \cdot \log(2/\delta)} + 2 \varepsilon_{\mathrm{eq}} + E_{\varepsilon_{\mathrm{eq}}},$$

where $E_{\varepsilon_{\mathrm{eq}}}$ falls with the product of the sample size and the number of transformations the approximate symmetry keeps. The source writes it in two branches: for a finite ambient group $G$ with $(2\mathrm{Lip}_{\varepsilon_{\mathrm{eq}}})^{\mathrm{ddim}} D^{\mathrm{ddim}} < |\mathrm{Stab}_{\varepsilon_{\mathrm{eq}}}| n\, \delta_{\mathrm{sep}}^{d_0}$, it is $\delta_{\mathrm{sep}}^{-d_0/2+1}$ times $\bigl((2\mathrm{Lip}_{\varepsilon_{\mathrm{eq}}})^{\mathrm{ddim}} D^{\mathrm{ddim}} / (|\mathrm{Stab}_{\varepsilon_{\mathrm{eq}}}| n)\bigr)^{1/2}$, and otherwise it is $\bigl((2\mathrm{Lip}_{\varepsilon_{\mathrm{eq}}})^{\mathrm{ddim}} D^{\mathrm{ddim}} / (|\mathrm{Stab}_{\varepsilon_{\mathrm{eq}}}| n)\bigr)^{1/d_0}$, where $D$ is the diameter of the input–label space, $\mathrm{ddim}$ its doubling dimension, $\mathrm{Lip}_{\varepsilon_{\mathrm{eq}}}$ the Lipschitz constant of the distortion conditions and $\delta_{\mathrm{sep}}$ the minimum separation of the group. Enforcing the symmetry therefore costs the additive term $2 \varepsilon_{\mathrm{eq}}$ and buys a factor $|\mathrm{Stab}_{\varepsilon_{\mathrm{eq}}}|$ on the effective sample size: on this wiki's reading the gain is the same kind as the one an exact symmetry buys, with the group size replaced by the number of transformations that hold to within $\varepsilon_{\mathrm{eq}}$.

```quote
Let $\epsilon>0$ be fixed. Assume that for a given ambient group $G$ the almost stabilizers $\mathsf{Stab}_{\epsilon}$ satisfy assumption (4.7) and that the assumptions of Corollary 4.3 hold for some finite $L=L_{\epsilon}>0$. Then with the notations of Proposition 4.1 we have with probability $\geq 1-\delta$ [...] $\mathsf{GenErr}(\mathcal{F},\{Z_{i}\},\mathcal{D})\lesssim n^{-1/2}\sqrt{\|\mathcal{F}\|_{\infty}\log(2/\delta)}+2\epsilon+(E_{\epsilon}),$ [...] The interpretation of the above terms is direct: the term $2\epsilon$ is the effect of approximate equivariance, and the term $(E_{\epsilon})$ includes the dependence on $|\mathsf{Stab}_{\epsilon}|$ and thus is relevant to the study of partial equivariance.
```

> [!notation]
> - $\mathcal{Z}$ — the space of input–label pairs the transformations act on: $\mathcal{Z} = \mathcal{X} \times \mathcal{Y}$, with the distance the two carry.
> - $Z_i$ — the $i$-th draw: a pair of an input and its label, drawn independently from $\mathcal{D}$.
> - $\mathrm{loss}$ — the half-width of the interval the losses take; the source writes it with the letter the wiki reserves for a bound on loss values.
> - $\varepsilon_{\mathrm{eq}}$ — the equivariance error the enforced symmetry allows, written by the source with the plain epsilon of its own notation.
> - $\mathrm{Stab}_{\varepsilon_{\mathrm{eq}}}$ — the set of transformations whose equivariance error on the class is at most $\varepsilon_{\mathrm{eq}}$; for $\varepsilon_{\mathrm{eq}} = 0$ it is a subgroup.
> - $G$ — the set of transformations of the inputs and of the labels; a group when $\varepsilon_{\mathrm{eq}} = 0$, and in general not.
> - $E_{\varepsilon_{\mathrm{eq}}}$ — the term of the bound that carries the sample size and the number of transformations the approximate symmetry keeps.
> - $d_0$ — the dimension of the space of orbit representatives of $\mathrm{Stab}_{\varepsilon_{\mathrm{eq}}}$: the dimension of $\mathcal{Z}$ less the dimension of the group.
> - $D$ — the diameter of the input–label space $\mathcal{Z}$.
> - $\mathrm{ddim}$ — the doubling dimension of the input–label space $\mathcal{Z}$, written $d$ by the source; the wiki reserves $d$ for the input dimension.
> - $\mathrm{Lip}_{\varepsilon_{\mathrm{eq}}}$ — the Lipschitz constant of the distortion conditions of Corollary 4.3, finite by the assumption of the theorem; the source writes it with the letter `L` and a subscript epsilon.
> - $\delta_{\mathrm{sep}}$ — the minimum separation of the group: the smallest distance between two of its elements, positive for a finite group and zero for a continuous one.
> - $\delta$ — the failure probability of the bound.
> - $\mathsf{d}$ — the distance on the input space, and $\mathsf{d}_G$ the distance on the set of transformations, which respects composition: for a finite group it is the minimum number of generators that express one transformation times the inverse of another. The two share one name with a subscript that says on which space the distance is measured, as a distance between functions does in the sequence-to-sequence notes of the catalogue; the subscript is a letter, and so an index, and is not part of either name.
> - $\mathrm{Gen}$ — the generalization error of the class on the sample: the largest gap between the risk and the empirical risk over the class.

## Proof

The function class is the class of [[Notation for data and models]], which [[The class of functions is a class of Lipschitz losses on a bounded interval]] takes to be the $1$-Lipschitz losses on $\mathcal{Z}$ with values in an interval; the wiki's symbol for it is used here unchanged.

[[petrache2023approximation]], Theorem 4.4, proved in Appendix A.3 of the source. The proof reduces the class to its restrictions to a measurable choice of orbit representatives of $\mathrm{Stab}_{\varepsilon_{\mathrm{eq}}}$ (Proposition 4.2), bounds the covering number of that space by the covering numbers of $\mathcal{Z}$ and of $\mathrm{Stab}_{\varepsilon_{\mathrm{eq}}}$ (Corollary 4.3), and feeds the result into the Dudley entropy integral of Proposition 4.1.

## Remarks

- The bound holds for every data distribution: it does not ask that the data have the symmetry, so it says nothing about whether the enforced symmetry is the right one. The bias of a mismatched symmetry is the approximation error, treated by [[The approximation error of an enforced symmetry is the symmetry defect of the data]].
- The transformations need not form a group and need not be finite; the source's assumption (4.7) is a covering bound on $\mathrm{Stab}_{\varepsilon_{\mathrm{eq}}}$ that a finite subset of a discrete group or a positive-measure subset of a compact group satisfies.
- The constant of the distortion conditions grows with $\varepsilon_{\mathrm{eq}}$, since a larger $\varepsilon_{\mathrm{eq}}$ admits transformations that oscillate more on the inputs; the source notes this and does not bound it.
- The result is a bound on the generalization error of the class, not on the risk of a particular predictor: it holds uniformly over the function class and is slack by the covering-number argument.