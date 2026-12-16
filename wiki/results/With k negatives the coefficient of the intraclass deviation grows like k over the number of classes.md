---
type: result
kind: theorem
summary: With k negatives drawn from the data distribution, the bound on the supervised loss of the mean classifier carries a coefficient of the intraclass deviation that grows with k, and is about k over the number of classes when k is small.
rigor: proved
provenance: published
source: "[[saunshi2019theoretical]]"
locator: "Theorem 6.1 (informal version); Theorem B.1"
independent-of: [architecture, initialization, algorithm, regime]
about: ["[[False negatives in contrastive learning]]"]
uses: ["[[Contrastive loss]]"]
review: draft
---

Let the inputs carry a finite set of latent classes $\mathcal{C}$ drawn from a distribution $\rho$, let the representation be any $f$ of a class $\mathcal{F}$ of functions bounded in norm by a radius $\varrho$, and let one anchor carry $k$ negatives drawn independently from the distribution of the inputs. Then the supervised loss of the mean classifier of the empirical minimizer $\hat{f}$ of the unsupervised loss is at most

$$\mathcal{L}_{\mathrm{sup}}^{\mu}(\hat{f}) \;\leq\; \alpha\, L_{\mathrm{un}}^{\neq}(f) + \beta\, s(f) + \nu\, \mathrm{Gen}_{M} ,$$

with constants that depend on $\rho$, and the coefficient of the intraclass deviation grows with the number of negatives: for uniform $\rho$ and $k \ll |\mathcal{C}|$ it is $\beta \approx k/|\mathcal{C}|$. The bound holds for any $\rho$, with the constants of the source's Theorem B.1, and the approximation $\beta \approx k/|\mathcal{C}|$ is its value for uniform $\rho$ and $k$ much below the number of classes. Since the representation wants the intraclass deviation $s(f)$ small, the term that the negatives cost the bound grows with the number of negatives while $k$ stays below the number of classes; the two other terms do not carry $k$.

> [!notation]
> - $\varrho$ — the radius of the ball of the class $\mathcal{F}$: the bound on the norm of every function of it. The source writes it `R`, which this wiki reserves for the risk, so this note writes the radius $\varrho$.
> - $\mathcal{C}$ — the set of latent classes of the inputs, a finite set, as in [[Uniform latent class distribution]].
> - $\rho$ — the distribution over the classes $\mathcal{C}$ from which the class of an input is drawn, as in [[Uniform latent class distribution]]; the bound below holds for any $\rho$.
> - $c$ — a class of $\mathcal{C}$; $c^{+}$ is the class of the anchor's positive and $c_{i}^{-}$ the class of its $i$-th negative.
> - $\mu$ — the mean classifier: the classifier whose row for each class is the mean of the representations of that class, of [[Contrastive loss]]. It stands as the superscript of the average supervised loss below.
> - $\mathcal{L}_{\mathrm{sup}}^{\mu}$ — the average supervised loss over tasks of distinct classes, of the mean classifier $\mu$: the average of [[Contrastive loss]] over tasks, with the classifier's best weight matrix replaced by the means of the representations of each class.
> - $\hat{f}$ — the empirical minimizer of the unsupervised contrastive loss over the training sample of $M$ blocks.
> - $L_{\mathrm{un}}^{\neq}$ — the unsupervised loss of a representation when the positive and the negative of every pair come from different classes: the part of the loss that false negatives inflate.
> - $s(f)$ — the intraclass deviation of $f$: the expectation over classes of the spectral norm of the covariance of $f$ within a class, times the mean norm of $f$ in that class.
> - $M$ — the number of blocks of the training sample the unsupervised loss is minimized over; the source writes it `M`.
> - $\mathrm{Gen}_{M}$ — a generalization term of that sample, tending to $0$ as $M$ grows.
> - $\alpha$, $\beta$, $\nu$ — constants that depend on the class distribution $\rho$; in the source's Theorem B.1 they are built from two probabilities of the class tuple $(c^{+},c_{1}^{-},\dots,c_{k}^{-})$ drawn from $\rho^{k+1}$ — that the positive's class recurs among the negatives, and that every negative is of the positive's class — with no uniformity anywhere in the statement, and for uniform $\rho$ and $k\ll|\mathcal{C}|$ the coefficient of the intraclass deviation is $\beta \approx k/|\mathcal{C}|$ (Theorem 6.1). The source writes the constant of the generalization term `\eta`, which this wiki reserves for the learning rate, so this note writes it $\nu$.

```quote
The coefficient $\beta$ of $s(f)$ increases with $k$, e.g. when $\rho$ is uniform and $k\ll|{\mathcal{C}}|$, $\beta\approx\frac{k}{|{\mathcal{C}}|}$. [...] When $\rho$ is close to uniform and the number of negative samples is $k=\Omega(|{\mathcal{C}}|)$, frequent class collisions can prevent the unsupervised algorithm from learning the representation $f\in{\mathcal{F}}$ that is optimal for the supervised problem.
```

## Proof

The source states the informal version in Section 6.1 and its formal version as Theorem B.1 of Appendix B.1, with the proof. The training negatives are drawn independently of the anchor's class; the conditioning belongs to the task distribution $\mathcal{D}$ the bound averages over, which draws $k+1$ classes conditioned on the positive's class not recurring among the negatives, and to the loss $L_{\mathrm{un}}^{\neq}$ that drops the recurring negatives. The intraclass deviation then has to be controlled with a coefficient that grows with $k$. The same appendix carries the competitive bound of the source's Section 5.2 for this $\hat{f}$ (Appendix B.2).

## Remarks

- The theorem is stated informally in the main text; the constants $\alpha$ and the generalization coefficient the source writes `\eta` are not given there, and only $\beta$ is said to depend on $k$. What the source claims about $k$ is the growth of that one coefficient.
- The regime the source names for the harm is $k = \Omega(|\mathcal{C}|)$, where class collisions are frequent; the approximation $\beta \approx k/|\mathcal{C}|$ is for $k \ll |\mathcal{C}|$. Neither is a threshold at which accuracy falls: the source's own claim of a threshold is experimental, in the same sentence pair that reports Figures 2(a) and 2(b), and it says the examples are illustrative (Appendix C).
- The bound is on the loss of the mean classifier and holds for every $f$ of the class $\mathcal{F}$; it does not say which $f$ an algorithm reaches, and it supposes the negatives are drawn from the marginal of the positive distribution, the sampling bias of [[Uniform latent class distribution]].
- The source reads this as the reason to prefer a different kind of negative rather than more of them, and pairs it with an algorithm that uses blocks of similar points (Section 6.3) and reports in its Section 8.1 that "using a lot of negative examples stops helping after a point" (Figure 2). [[A larger concentration parameter does not always improve hard negative sampling]] is the counterpart in another paper.
