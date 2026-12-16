---
type: result
kind: proposition
summary: The contrastive loss with negatives drawn from the hardness-biased distribution converges, as the concentration parameter grows without bound, to the worst-case loss over the distributions supported on true negatives of the anchor.
rigor: proved
provenance: published
source: "[[robinson2021contrastive]]"
locator: "Proposition 3, Section 4.1"
independent-of: [data, architecture, initialization, algorithm, regime]
about: ["[[False negatives in contrastive learning]]"]
uses: ["[[InfoNCE loss]]"]
review: draft
---

Let the inputs carry latent classes, let $f$ map an input to the sphere of radius $1/\texttt{t}$, and let the negatives of one anchor be drawn from the distribution $q_\beta^-$ that the source proposes: the distribution `p` reweighted by an exponential of the inner product of the anchor's embedding with the candidate, raised to the concentration parameter $\beta \geq 0$, and conditioned on the candidate being of a different class from the anchor. Then as $\beta$ grows without bound the loss of $f$ under that negative distribution converges to the worst case over the distributions whose support is disjoint from the anchor's class,

$$\ell_{\mathrm{CL}}(f, q_\beta^-) \;\longrightarrow\; \ell_{\mathrm{CL}}^\star(f) = \sup_{q \in \Pi} \ell_{\mathrm{CL}}(f, q) , \qquad \beta \to \infty ,$$

for any embedding into that sphere. The hardness-biased family therefore interpolates between the marginal case $\beta = 0$, which is the debiased loss of [[chuang2020debiased]], and an adversary that puts all of its mass on the true negatives the embedding finds hardest; at the limit every weight on the negatives sits at the hardest of them.

> [!notation]
> - $\ell_{\mathrm{CL}}(f, q)$ — the contrastive loss of an embedding $f$ when the negatives of the anchor are drawn from the distribution $q$ on the inputs, as [[robinson2021contrastive]] writes it with `$\mathcal{L}$`. The wiki's `$\mathcal{L}$` is the training objective as a function of the parameters and its `$\ell$` is the loss on one example with a label, neither of which this is, so this note writes the loss of one anchor $\ell_{\mathrm{CL}}$.
> - $\ell_{\mathrm{CL}}^\star$ — the limit of that loss as the concentration parameter grows without bound: the supremum of $\ell_{\mathrm{CL}}(f, q)$ over the distributions $q$ whose support is disjoint from the anchor's class.
> - $M(x)$ — the essential supremum of $f(x)^{\top} f(x^{-})$ over the true negatives $x^{-}$ of the anchor $x$: the largest similarity the true negatives reach under the embedding.
> - $\mathcal{G}$ — the event, for a fixed anchor $x$ and a fixed $\varepsilon > 0$, that the inner product $f(x)^{\top} f(x^{-})$ of a negative drawn from $q_\beta^-$ is within $\varepsilon$ of $M(x)$; the complement of it carries the probability $\mathrm{e}^{-\beta\varepsilon/2}$ up to a constant of $x$.
> - $\varepsilon$ — the tolerance of the splitting argument above: the gap within which a negative drawn from $q_\beta^-$ is counted as near the supremum $M(x)$, and away from which its probability tends to $0$ as $\beta$ grows.
> - $\rho$ — the distribution over the latent classes of the inputs, as in [[Uniform latent class distribution]]; it enters the setting of the source, not the statement of the proposition.
> - $q_\beta^-$ — the negative sampling distribution of [[robinson2021contrastive]]: the data distribution reweighted by an exponential of the inner product of the anchor's embedding with the candidate to the power $\beta$, conditioned on the candidate being of a different class from the anchor.
> - $\beta$ — the concentration parameter of $q_\beta^-$: how strongly the distribution up-weights the candidates the embedding finds similar to the anchor. It is $0$ for the marginal case.
> - $\Pi$ — the set of distributions on the inputs whose support is disjoint from the inputs of the anchor's class: the distributions allowed to be false-negative-free.
> - $Q$ — the number of negatives of one anchor in the denominator of the loss, the source's `Q`.

```quote
Note that $q_{\beta}^{-}$ and $q_{\beta}$ both depend on $x$, but we suppress the dependance from the notation. [...] Let $\mathcal{L}^{*}(f)=\sup_{q\in\Pi}\mathcal{L}(f,q)$. Then for any $t>0$ and $f\mathrel{\mathop{\mathchar 58\relax}}\mathcal{X}\rightarrow\mathbb{S}^{d-1}/t$ we observe the convergence $\mathcal{L}(f,q^{-}_{\beta})\longrightarrow\mathcal{L}^{*}(f)$ as $\beta\rightarrow\infty$.
```

## Proof

$$\bigl\lvert \ell_{\mathrm{CL}}^\star(f) - \ell_{\mathrm{CL}}(f, q_\beta^-)\bigr\rvert \;\leq\; \mathrm{e}^{1/t}\, \mathbb{E}_{x \sim p}\, \mathbb{E}_{x^{-} \sim q_\beta^-} \bigl\lvert M(x) - f(x)^{\top} f(x^{-}) \bigr\rvert ,$$

where $M(x)$ is the essential supremum of $f(x)^{\top} f(x^{-})$ over the true negatives of the anchor $x$. The source shows that the inner expectation tends to $0$ as $\beta$ grows: it splits on the event $\mathcal{G}$ that the inner product is within $\varepsilon$ of $M(x)$, bounds the contribution of the complement by $\mathrm{e}^{-\beta\varepsilon/2}$ over the probability that the inner product is near the supremum, and uses dominated convergence. The supremum defining $\ell^\star(f)$ is attained at the points of largest inner product with the anchor: Section 4.1 characterizes it analytically and says the family $q_\beta^-$ defines a lower bound that becomes tight as $\beta \to \infty$.

## Remarks

- The proposition is about the population loss of a fixed embedding and about the limit of the negative distribution; it says nothing about training a network, and the source's Theorem 4 goes on to characterize the optimal embeddings of $\ell^\star$ as class-invariant and as solving a ball-packing problem on the sphere, under a finite set of classes.
- Conditioning on true negatives is only approximated in practice, the positive distribution being replaced by augmentations, so the limit is not reached by what is trained: [[A larger concentration parameter does not always improve hard negative sampling]] is the source's own measurement of what happens then.
- The condition on the class distribution: the source assumes $\rho$ uniform "for simplicity" in its setup (Section 3), and the proof of Proposition 3 in Appendix A.1 uses only the conditioning of $q_\beta^-$ on true negatives and the support of $p$; the uniformity is a condition of its Theorem 5, not of this proposition. [[Uniform latent class distribution]] is therefore recorded here for the setting of the paper and not as a hypothesis the proof needs.
- The concentration parameter enters the negative distribution, not the fraction of same-class negatives: [[With k negatives the coefficient of the intraclass deviation grows like k over the number of classes]] bounds what more negatives cost the supervised loss, and this proposition says what the hardest of them become in the limit. The two are about different knobs of the same batch.
