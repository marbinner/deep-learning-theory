---
type: result
summary: In the long-tailed mixture model, every subpopulation-coupled algorithm's expected error exceeds the optimum by a sum over multiplicities of the subpopulations it does not fit, discounted by the coupling strength.
rigor: proved
kind: theorem
provenance: published
source: "[[feldman2020does]]"
locator: "Theorem 3.2"
about: ["[[Memorization and the long tail]]", "[[Long-tailed mixture model]]"]
uses: ["[[Label memorization (definition)]]"]
assumes: ["[[Subpopulations of a long-tailed mixture]]", "[[Point frequencies drawn independently from a prior]]", "[[Labeling function drawn from a prior]]"]
independent-of: [architecture, initialization, objective, algorithm, regime]
review: draft
---

Let the long-tailed mixture model of [[Subpopulations of a long-tailed mixture]] hold, with the frequency prior $\rho$ of [[Point frequencies drawn independently from a prior]] and the labeling prior $\mathcal{P}$ of [[Labeling function drawn from a prior]], and let $\mathcal{A}$ be a subpopulation-coupled algorithm: for a coupling-strength vector whose entry at multiplicity $\ell$ is $c_\ell$, for every dataset and every point $x$ of multiplicity $\ell$ in it, the total variation distance between the distribution of the algorithm's prediction on $x$ and the distribution of its prediction on a fresh point of the same subpopulation is at most $1 - c_\ell$ (Definition 3.1 of the source). Then the expected error exceeds the optimum by

$$\overline{\mathtt{err}}(\rho, \mathcal{P}, \mathcal{A}) \ge \mathtt{opt}(\rho, \mathcal{P}) + \mathbb{E}_{D \sim \mathcal{D}_\rho^{[N]},\, f \sim \mathcal{P},\, S \sim (M_D, g_f)^n}\left[\sum_{\ell \in [n]} c_\ell\, \tau_\ell \cdot \mathtt{errn}_S(\mathcal{A}, \ell)\right],$$

where $\tau_\ell$ is the coefficient of [[Not fitting a training example costs excess error on long-tailed data]], $\mathtt{errn}_S(\mathcal{A}, \ell)$ is the expected fraction of the points of multiplicity $\ell$ in $S$ that the algorithm mislabels, $g_f$ is the labeling function of the mixture that assigns to each point the label $f$ of the index of its subpopulation, and $M_D$ is the mixture distribution whose component frequencies are drawn from $\rho$. The cost of not fitting a subpopulation is therefore the cost of the unstructured model discounted by the coupling strength.

```quote
#### Theorem 3.2 .

Let $\{M_{i}\}_{i\in[N]}$ be subpopulations over sub-domains $\{X_{i}\}_{i\in[N]}$ and let $\pi$ and ${\mathcal{F}}$ be some frequency and label priors.
Then for every $\Lambda$-subpopulation-coupled learning algorithm ${\mathcal{A}}$:

$$\overline{\mathtt{err}}(\pi,{\mathcal{F}},{\mathcal{A}})\geq\mathtt{opt}(\pi,{\mathcal{F}})+\mathop{\mathbf{E}}_{D\sim{\mathcal{D}}_{\pi}^{[N]},f\sim{\mathcal{F}},S\sim(M_{D},L_{f})^{n}}\left[\sum_{\ell\in[n]}\lambda_{\ell}\tau_{\ell}\cdot\mathtt{errn}_{S}({\mathcal{A}},\ell)\right],$$

where $\tau_{\ell}$ is defined in Thm. 2.3.
```

> [!notation]
> - $\overline{\mathtt{err}}$ — the expected error of an algorithm: the expectation, over the draw of the mixture and the labeling function, of the error of the algorithm's prediction. The source writes it as an overline on `err`.
> - $\mathtt{opt}$ — the optimal expected error over all algorithms on the same problem.
> - $\mathtt{errn}_S(\mathcal{A}, \ell)$ — the normalized error at multiplicity $\ell$: the expected fraction of the points of multiplicity $\ell$ in the sample that the algorithm's prediction mislabels; the source defines it in Section 4.
> - $c_\ell$ — the coupling strength at multiplicity $\ell$: the total variation distance between the algorithm's prediction on a point of multiplicity $\ell$ and on a fresh point of the same subpopulation is at most $1 - c_\ell$; the source writes the vector of them `$\Lambda$` and its entries `$\lambda_\ell$`.
> - $g_f$ — the labeling function of the mixture: the label of a point is $f$ of the index of its subpopulation; the source writes it `$L_f$`.
> - $M_D$ — the mixture distribution: the component $M_i$ has the frequency that the draw $D$ gives the subpopulation $i$; the source writes it `$M_D$`.
> - $\tau_\ell$ — the cost coefficient at multiplicity $\ell$, from [[Not fitting a training example costs excess error on long-tailed data]].
> - $\rho$ — the frequency prior list, from [[Point frequencies drawn independently from a prior]]; the source writes `\pi`.
> - $\mathcal{P}$ — the prior over labeling functions of the subpopulations, from [[Labeling function drawn from a prior]]; the source writes `${\mathcal{F}}`.
> - $\mathcal{A}$ — the algorithm whose expected error is bounded; the wiki's algorithm property names the training procedure.

## Remarks

- The theorem generalizes Theorem 2.3 of the source to the mixture model: the same coefficients $\tau_\ell$ appear, discounted by the coupling strengths, and the mislabeled points are counted by their subpopulation's multiplicity.
- The coupling condition is the assumption that makes the theorem about structured data: the algorithm's prediction on a point of a subpopulation is close to its prediction on a fresh point of that subpopulation. The source shows that $k$-nearest-neighbour-like algorithms satisfy it (Section 3.1), and proves that an approximately margin-maximizing linear classifier is subpopulation-coupled when the sampled points are $(\tau, \tau^2/(8\sqrt{n}))$-independent with high probability (Theorem 3.5), and says deep networks are likely to exhibit it without proving it.
- It suffices for the coupling to hold with high probability over the choice of dataset; the conclusion then holds up to an additional failure probability (Section 3).
- The disjoint-support assumption of the mixture model can be relaxed when the overlap between subpopulations is small, by modifying the components and changing the marginal distribution by at most a small total variation distance (Section 3).
