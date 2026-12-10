---
type: paper
title: "Not All Language Model Features Are One-Dimensionally Linear"
authors: [Joshua Engels, Eric J. Michaud, Isaac Liao, Wes Gurnee, Max Tegmark]
year: 2024
venue: "International Conference on Learning Representations (ICLR) 2025"
arxiv: "2405.14860"
summary: Defines irreducible multi-dimensional features and finds, with sparse autoencoders, circular representations of days of the week and months of the year in GPT-2, Mistral 7B and Llama 3 8B that the models use for modular arithmetic.
review: draft
---

## What it shows

- Generalises the one-dimensional feature of the linear representation hypothesis to a feature of any dimension $n_{\text{feat}}$, and defines reducibility: a feature is reducible if some rotation and translation make its distribution separable (a product of its marginals) or a mixture (one part lower dimensional and never active with the other) (Definition 2); a feature that is not reducible is irreducible. Two indices measure the degrees: the separability index, the minimum mutual information over all rotations, and the $\varepsilon$-mixture index, the largest fraction of the active points that a band around zero can contain (Definition 3).
- Restates the one-dimensional superposition hypothesis and states a multi-dimensional one: hidden states are a sum of many sparse low-dimensional irreducible features with pairwise $\delta$-orthogonal projection matrices (Hypothesis 2), a stricter version of the first.
- Finds the features with sparse autoencoders: cluster the dictionary elements by cosine similarity, reconstruct each hidden state from the elements of one cluster, and test the reconstruction for irreducibility. Applied to GPT-2 and Mistral 7B this recovers circular representations of the days of the week, the months of the year and the years of the twentieth century (Section 4, Figures 1, 3 and 15).
- Shows the circles are used: on the Weekdays and Months tasks — "Two days from Monday is", "Four months from January is" — Llama 3 8B and Mistral 7B reach 29/49 and 143/144, and 31/49 and 125/144 correct answers, while both get trivial accuracy on the plain modular-addition form of the same problems, and GPT-2 gets 8/49 and 10/144 despite having the circles (Table 1).
- Intervenes causally on the circle: replacing the model's projection on the two-dimensional subspace the circular probe fits by the clean point of the circle of $\alpha_{j'}$, and average-ablating the rest, reproduces almost the whole effect of patching the whole layer on the Weekdays task (Figure 6); off-distribution interventions that sweep the radius and the angle show the model treats the circle as a two-dimensional representation with the day encoded in the angle (Figure 7).
- Reports that the SAE plane found by clustering supports the same interventions and is more robust to shifting the layer than a probe trained per layer (Figure 8), and that a synthetic "[very early/very late] on [weekday]" dataset maps intermediate quantities to their expected place along the circle, so the representation is continuous in time (Figure 9, Section 5.3).

> [!notation]
> - $n_{\text{feat}}$ — the dimension of a feature: the number of coordinates the map into $\mathbb{R}^{n_{\text{feat}}}$ has. The source writes `d_f`.
> - $\varepsilon$ — the width of the band around zero that the $\varepsilon$-mixture index measures.
> - $f_{\text{feat}}$ — a feature: a map from a subset of the input space into $\mathbb{R}^{n_{\text{feat}}}$. The source writes `\mathbf{f}`.
> - $\operatorname{sep}(f_{\text{feat}})$ — the separability index of a feature: the minimum mutual information between the two parts over all rotations. The source writes `S(\mathbf{f})`.
> - $M_\varepsilon(f_{\text{feat}})$ — the $\varepsilon$-mixture index: the largest fraction of the active points that a band of width $\varepsilon$ around zero can contain. The source writes `M_\epsilon(\mathbf{f})`.
> - $\delta$ — the orthogonality level of the superposition hypothesis: two projection matrices are $\delta$-orthogonal if the dot product of any two unit vectors in their column spaces is at most $\delta$.
> - $\alpha$, $\beta$, $\gamma$ — the day or month token, the duration token and the target token of the Weekdays and Months tasks, with $\alpha + \beta = \gamma$ as the paper writes it.
> - $\mathrm{circle}(\alpha)$ — the two coordinates $(\cos(2\pi\alpha/7), \sin(2\pi\alpha/7))$ for days and $(\cos(2\pi\alpha/12), \sin(2\pi\alpha/12))$ for months, the point on the circle the day or month $\alpha$ is encoded at.
> - $r$, $\omega$ — the radius and the angle of an off-distribution intervention, as the paper writes them (the angle is `theta` there).
> - $P$, $W_{\text{pca}}$ — the linear probe from the top $k$ principal components to the unit circle, and the matrix of those components ($k = 5$ in the experiments). The source writes them in bold.

## Limits

- The tests of irreducibility are statistical, not intervention based, and the paper's own limitations say it is unclear why few more interpretable multi-dimensional features were found, whether the higher-dimensional ones were missed, and whether the clustering is powerful enough.
- The circles are found in the hidden states of a language model, not in a positional encoding: the day is a property of the token, and the paper does not relate the circle to how the model encodes position or length.
- The intervention results are on two 8B-scale models on two synthetic tasks; the paper's evidence that the circles are "the fundamental unit of computation" for these tasks is the agreement of the intervention effect with whole-layer patching, not a proof about the circuit.
- The continuity result is one synthetic dataset plotted in the top two principal components of layer 30 of Mistral 7B; it shows intermediate inputs land between the vertices, not that the model computes with the continuum.