---
type: open-problem
summary: "Which properties of an activation distribution predict whether a wider dictionary splits a feature or recovers a previously missing one?"
home: "[[Open problems]]"
prerequisites: ["[[Feature splitting]]", "[[Sparse autoencoders]]"]
status: open
review: draft
---

> [!open]
> Given an activation distribution and two sparse autoencoder dictionaries of increasing width trained on it, which properties of the distribution determine whether the wider dictionary splits a feature that the narrower dictionary tracks into finer features, or recovers a feature for which the narrower dictionary had no dedicated latent?

## The question

A wider sparse autoencoder dictionary changes a narrower dictionary's description of an activation distribution in two different ways. In [[Feature splitting]], a feature that one latent tracks in the narrower dictionary is tracked by several more specific latents in the wider one, as when a San Francisco feature of the 1M-feature Claude 3 Sonnet sparse autoencoder splits into two features in the 4M one and eleven in the 34M one ([[templeton2024scaling]], Section 3.1.1). In recovery, the wider dictionary contains a feature for a concept for which the narrower dictionary has no dedicated feature, as with the group of earthquake features that appears in the 4M and 34M autoencoders with no analog in the inspected neighbourhood of the 1M sparse autoencoder, nor among its nearest 1M neighbours ([[templeton2024scaling]], Section 3.1.1), or as larger dictionaries cover rarer concepts ([[templeton2024scaling]], Section 3.2). A wider dictionary can also remain far from both outcomes: in a synthetic nested-feature experiment, doubling the dictionary size from 256 to 512 raises the matched-feature fraction only from 0.001 to 0.036 and produces splits in 5 of 20 runs ([[plascencia2026diffuse]], Section 5).

The question is what property of the activation distribution, together with the dictionary width and the training objective, decides which of these outcomes occurs for a given feature. No source opened for this page states the question as a formal conjecture or theorem. What is missing for a precise statement is, first, a common definition of the properties of the distribution to condition on — for example its sparsity or concept frequencies, the joint support and range variation of features, hierarchy, the dimensionality of the feature's support, or the convex hulls of its concept sets — and second, a common definition of the outcome: whether two latents count as a split of one feature, whether a concept without a dedicated latent in the narrower dictionary counts as recovered, and how the answer depends on the width, the sparsity objective and the optimizer. The MAIS-O43 protocol fixes such definitions for one synthetic generator ([[plascencia2026diffuse]], Section 3), but the papers collected here do not share one. This page therefore states no conjecture of its own and records the partial results toward an answer.

## What is known

### What trained sparse autoencoders show

![[A larger sparse autoencoder splits a feature into finer features]]

![[Feature splitting in a wider Gemma Scope dictionary]]

![[A larger sparse autoencoder finds features for concepts missing from a smaller one]]

![[Feature splitting is more frequent in sparser sparse autoencoders]]

The evidence from language-model sparse autoencoders establishes that both splitting and the appearance of previously missing concepts occur as dictionary width grows, and that concept frequency and sparsity change how often they occur. In Claude 3 Sonnet, the frequency at which a concept becomes more than half likely to have a dedicated feature is slightly below the inverse of the number of alive features, and the curves for the three dictionary sizes approximately overlap when frequency is rescaled by that number ([[templeton2024scaling]], Section 3.2).

![[The dictionary size at which a sparse autoencoder finds a concept tracks the frequency of the concept]]

In Gemma Scope dictionaries, feature absorption, a failure in which the more general latent stops firing where a more specific latent fires in its place, also becomes more frequent with width and sparsity ([[chanin2024absorption]], Section 5.3).

![[Feature absorption rate rises with dictionary width and sparsity]]

These measurements are trends in particular models, though Templeton et al. report the training frequency at which a dictionary with a given number of alive features is more than half likely to include a concept, and Chanin et al. evaluate absorption in Gemma-2-2B, Qwen2 0.5B and Llama 3.2 1B and measure splitting in Gemma Scope dictionaries ([[chanin2024absorption]], Sections 4 and 5.3; [[templeton2024scaling]], Section 3.2).

### What theory says about the distribution

For nonnegative $\ell_1$-penalized dictionary learning, optimality forces feature directions and joint distributions to satisfy a convex-hull condition, and a hierarchy whose child fires only with its parent violates it unless the two atoms align completely ([[dorrell2026optimality]], Sections 4 and 5). The paper explains splitting and absorption as ways to turn hierarchical features into mutually exclusive categories that the objective stabilizes.

![[A locally optimal sparse dictionary satisfies a convex-hull condition on its features]]

![[Hierarchical features are unstable in a locally optimal sparse dictionary]]

A related residual condition says that a feature which the dictionary does not encode can be stably left in the residual when it varies widely while each learned atom is inactive, whereas a hierarchical sub-feature that is inactive whenever its parent is inactive is forced into its parent's atom ([[dorrell2026optimality]], Section 5).

![[A missing feature is stably left in the residual when it varies while the learned atoms are inactive]]

In the wide-dictionary limit, the same objective has a globally optimal solution with one atom per datapoint, and the narrowest globally optimal dictionary is governed by the penalty strength, the optimal bias and the number of rays from that bias needed to hit every datapoint farther than the penalty from it; the source concludes that splitting continues indefinitely as dictionary size grows ([[dorrell2026optimality]], Section 7 and Appendix F).

![[The wide-dictionary limit of nonnegative sparse dictionary learning splits data into rays from the optimal bias]]

The sparsity objective itself favors splitting when a feature and a residual are carried by two latents: in the two-latent cross-latent feature leakage model, both per-sample $\ell_1$ and TopK objectives strictly prefer a split or absorption over the ideal orthogonal decomposition at equal reconstruction fidelity ([[jin2026crosssample]], Section 4.1).

![[Per-sample sparsity objectives favor feature splitting and absorption]]

A feature whose activation distribution varies over a subspace of dimension at least two also forces fragmentation under a fixed co-activation budget: covering the feature slice within a given error with at most $k$ active decoder directions needs many atoms when $k$ is smaller than the feature dimension, while a basis suffices when $k$ reaches it, and adding a non-basis unit direction inside the subspace strictly lowers the $\ell_1$-regularized population risk even when the basis already reconstructs the feature exactly — for a penalty between zero and the slice radius divided by the square root of the feature dimension, and for a direction not equal to either sign of any basis vector ([[dalili2026subspace]], Section 3). The source also proposes a subspace-aware sparse autoencoder and reports lower absorption on GPT-2 and Mistral-7B, and, in matched-budget GPT-2 comparisons, lower absorption for concept families and more accurate prediction of their members at a reconstruction cost ([[dalili2026subspace]], Section 6).

![[Covering a multi-dimensional feature with few active decoder directions requires many atoms]]

![[Adding a non-basis decoder direction lowers the L1 population risk of a multi-dimensional feature]]

For a different notion of what makes a feature hard to represent by one atom, a concept can be separated from the rest of the data by one ReLU neuron if and only if its convex hull is disjoint from the closed convex hull of its complement, and the source gives the corresponding condition for separation by finitely many neurons and relates it to feature splitting and absorption ([[zhang2026geometric]], Section 4.1 and Appendix A.4).

![[A concept is separated by one ReLU neuron if and only if its convex hull is disjoint from the convex hull of its complement]]

### A synthetic benchmark

The nested-feature experiment of the MAIS-O43 protocol is the only source here that fixes a generator and varies nesting, penalty and dictionary size over a grid while measuring recovery, merging and splitting directly ([[plascencia2026diffuse]], Section 3). Across 200 canonical fits in ten cells, it finds no full recovery and no merge, and a diffuse phase with near-perfect reconstruction but aligned atoms far from the true features and codes about an order of magnitude denser than the ground truth.

![[A nested-feature sparse autoencoder experiment reaches a diffuse phase with no full recovery or merging]]

Within that experiment, doubling the dictionary size from 256 to 512 is the strongest lever in the measured grid, larger than any change in nesting fraction or penalty, and is the only setting that produces splits ([[plascencia2026diffuse]], Section 5).

![[Dictionary size is the strongest lever in the nested-feature sparse autoencoder experiment]]

The paper reports that nesting has almost no effect on alignment in its grid, and that zero recoveries and zero merges persist across a 3,300-fit companion grid under a minibatch optimizer, with occasional splits only at the larger dictionary size ([[plascencia2026diffuse]], Sections 5 and 6). It cautions that trained amortized sparse autoencoders are not minimizers of the exact-coding two-feature theory, so the absence of merges does not show that optimization missed a global minimum ([[plascencia2026diffuse]], Section 7).

## What a solution would have to show

As the page's own framing of the open question, not a claim from any source, a precise statement would have to name a quantity or condition on the activation distribution and the dictionary width that predicts, or bounds, the outcome for a specified dictionary learner. At minimum, it would have to do four things.

1. Define the properties of the distribution that enter the predictor. The results above point to at least four distinct candidates: the frequency and sparsity of the feature ([[templeton2024scaling]], Section 3.2; [[chanin2024absorption]], Section 5.3); the joint support of co-occurring features, including range independence and hierarchy ([[dorrell2026optimality]], Sections 4 and 5); the dimensionality of the feature's support and its covering geometry ([[dalili2026subspace]], Section 3); and the convex hulls of concepts ([[zhang2026geometric]], Section 4.1). No source shows that these candidates reduce to one another or orders them when they disagree.

2. State the outcome for a feature in terms of the two dictionaries. A solution must say when several atoms count as a split of one feature rather than unrelated features, when a newly present atom counts as recovery rather than a refinement of a coarser feature, and how the answer changes with the threshold used to align atoms, as in the cosine thresholds for recovery, merging and splitting in the nested-feature experiment ([[plascencia2026diffuse]], Section 3) and the $k$-sparse-probe threshold for splitting in the language-model experiments ([[chanin2024absorption]], Section 5.3).

3. Connect the distribution to what the learner actually produces. The optimality conditions of [[dorrell2026optimality]] are necessary, not sufficient, and are derived for vanilla dictionary learning rather than an amortized encoder (Section 8). The covering bound and risk result of [[dalili2026subspace]] concern a single-feature slice and the $\ell_1$ risk, not training dynamics or TopK objectives (Section 3.2 and Appendix E.1). The two-latent lemma of [[jin2026crosssample]] compares a local activation pattern at equal reconstruction fidelity, not the global minimizer of a full sparse autoencoder objective (Section 4.1). A solution would have to say how these population conditions survive finite-width optimization, amortization and minibatch training, which the diffuse phase of [[plascencia2026diffuse]] shows can settle far from the true features (Section 7).

4. Show the predictor works across both outcomes. The existing evidence treats splitting and recovery mostly in separate settings: frequency predicts whether a concept has a feature at a given width ([[templeton2024scaling]], Section 3.2), hierarchy predicts instability and explains splitting and absorption ([[dorrell2026optimality]], Section 4), multi-dimensional support forces many atoms ([[dalili2026subspace]], Section 3), and the synthetic nested-feature experiment finds almost no recovery or merging while still showing occasional splits at the larger width ([[plascencia2026diffuse]], Section 5). A solution would have to derive from the same distribution and width whether a feature is split into more atoms, left without a dedicated atom, or recovered as a new dedicated atom as the width increases.

## Approaches tried

- **Measuring splitting and absorption in language-model dictionaries.** Chanin et al. measure splitting with $k$-sparse probes and absorption with integrated-gradients ablation on Gemma Scope dictionaries, finding that both rise with sparsity and that absorption rises with width, and they reproduce absorption in dictionaries trained on Qwen2 0.5B and Llama 3.2 1B ([[chanin2024absorption]], Section 5.3). Templeton et al. compare feature neighborhoods across the 1M, 4M and 34M Claude 3 Sonnet dictionaries and measure concept coverage against training frequency ([[templeton2024scaling]], Sections 3.1 and 3.2). These studies report trends across particular models and a frequency threshold for concept-feature presence, not a general predictor of splitting or recovery across activation distributions.

- **Optimality conditions for dictionary learning.** Dorrell derives necessary first-order conditions on feature-feature and feature-residual relationships and shows how hierarchy, residuals and structure in the wide-dictionary limit follow from them, testing pairwise conditions on a GPT-2 small sparse autoencoder in and out of distribution ([[dorrell2026optimality]], Sections 4–7 and Appendix F). The conditions are necessary rather than sufficient, apply to vanilla dictionary learning, and do not say whether a trained amortized encoder reaches the constrained optima ([[dorrell2026optimality]], Section 8).

- **Per-sample sparsity and cross-sample regularization.** Jin et al. show in a two-latent leakage model that per-sample $\ell_1$ and TopK objectives favor splitting and absorption, and propose a cross-sample consistency regularizer that reduces splitting and absorption in experiments ([[jin2026crosssample]], Sections 4.1 and 5–6). The theoretical analysis is a local comparison at fixed reconstruction fidelity, and the experiments measure the regularizer's effect on splitting and absorption rather than predicting from the distribution which features will split as width grows ([[jin2026crosssample]], Section 4.1).

- **Geometry of multi-dimensional features.** Dalili and Mahdavi prove that covering a feature supported in a subspace of dimension at least two with few co-active decoder directions requires many atoms, and that adding a non-basis direction inside the subspace lowers the $\ell_1$ population risk; they build a subspace-aware sparse autoencoder that reduces absorption on GPT-2 and Mistral-7B ([[dalili2026subspace]], Sections 3 and 6). The theory targets a single-feature slice and the $\ell_1$ risk, and the paper says it does not establish preferences for other objectives such as TopK ([[dalili2026subspace]], Section 3.2).

- **Concept geometry and representability.** Zhang et al. formalize concept learning as set alignment and give convex-hull conditions for separation by one neuron or finitely many neurons, relating the framework to splitting and absorption ([[zhang2026geometric]], Section 4.1 and Appendix A.4). These results characterize representability when the encoder and number of neurons can be chosen freely, not what training learns or which of a split or a recovered feature occurs as dictionary width increases ([[zhang2026geometric]], Section 4).

- **A controlled synthetic phase diagram.** Plascencia implements the MAIS-O43 protocol over 10 canonical cells and a 165-cell companion grid, finding a dominant diffuse phase with zero recoveries and zero merges, occasional splits at dictionary size 512, and dictionary size as the strongest measured lever ([[plascencia2026diffuse]], Sections 5 and 6). The experiment covers one synthetic generator and two dictionary sizes relevant to recovery, and the paper notes that it does not resolve the theoretical origin of the diffuse phase or transfer to trained amortized sparse autoencoders without further argument ([[plascencia2026diffuse]], Section 7).
