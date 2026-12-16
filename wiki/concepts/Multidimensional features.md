---
type: concept
summary: "Features that occupy more than one direction, such as circles for periodic quantities, against the picture of one feature per direction."
home: "[[Interpretability]]"
prerequisites: ["[[Linear representation hypothesis]]", "[[Superposition]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Some features of trained language models are not single directions: sparse autoencoders find the days of the week, the months of the year and the years of the twentieth century arranged on circles in GPT-2 and Mistral 7B, a feature whose distribution no rotation and translation splits into independent or non-co-occurring parts, and intervening on the circular subspace changes the model's answer to calendar questions; a vector dictionary of a sparse autoencoder must cover such a feature with many directions, and its $\ell_1$ objective prefers more of them.

**Multidimensional features** are features that occupy more than one direction of the activation space, against the picture of the [[Linear representation hypothesis|linear representation hypothesis]] in which every concept is a single direction read by a projection. [[engels2024not]] give the idea its definition and its evidence: a feature is a function from inputs into $\mathbb{R}^D$, and it is a *true* multi-dimensional feature when no rotation and translation of its distribution is a product of its parts or a mixture with a part at zero — an [[Irreducible multi-dimensional feature|irreducible multi-dimensional feature]]. Their search finds such features in GPT-2 and Mistral 7B: the days, the months and the years lie on circles, in order around the circle, and the paper's interventions on the circular subspace change the model's answers to calendar questions. [[dalili2026subspace]] take the consequence for [[Sparse autoencoders|sparse autoencoders]]: a dictionary of single directions must cover a feature in a subspace of dimension $D_i \ge 2$ with many of its atoms when few are active at once, and the $\ell_1$ penalty prefers adding a direction inside the subspace even when a basis already reconstructs the feature exactly. The question the page is about is whether the unit of representation in a language model is a direction or a subspace, and what changes if it is a subspace: the [[Multi-dimensional superposition hypothesis]], a stricter form of [[Superposition]], the reading of the circles as features, and the split of [[Feature splitting and absorption|feature splitting]] as a geometric necessity rather than a failure of training. The evidence is empirical and preliminary — three models, a handful of features — and the source itself calls its definitions statistical rather than intervention-based.

```figure
id: multidimensional-features-circle
title: A circle is one feature; a basis dictionary splits it into directions
about: A schematic of the article's claim, in two planes. On the left, the seven days of the week sit at the vertices of a circle in a two-dimensional subspace, one feature whose value is the angle, as in [[GPT-2 represents days, months and years on circles]]. On the right, the same circle is covered by unit directions of a sparse-autoencoder dictionary, several active at once on each input, as in [[Covering a multi-dimensional feature with few active decoder directions requires many atoms]] and [[Adding a non-basis decoder direction lowers the L1 population risk of a multi-dimensional feature]]. The lead paragraph says this.
frame: -1.2 .. 11.2 | -1 .. 4.6
circle: (2.6, 1.9) | 1.15 | one feature: the day, an angle
dot: (2.6, 3.05) | Monday | above
dot: (3.71, 2.69) | Tuesday | right
dot: (1.49, 2.69) | Sunday | left
dot: (2.6, 0.75) | | below
dot: (3.71, 1.11) | | 
dot: (1.49, 1.11) | | 
text: (4.3, 3.9) | one feature, two directions | grey
circle: (8.2, 1.9) | 1.15 | | grey
dot: (8.2, 3.05) | | 
dot: (9.31, 2.69) | | 
dot: (7.09, 2.69) | | 
dot: (8.2, 0.75) | | 
dot: (9.03, 1.32) | | 
dot: (7.37, 2.48) | | 
dot: (9.03, 2.48) | | 
dot: (7.37, 1.32) | | 
text: (9.9, 3.9) | many directions | grey
```

## Intuition

The picture the wiki's [[Superposition]] page builds is of directions: a layer stores more features than it has dimensions by giving each feature a direction, the directions are almost orthogonal, and the interference between them is the price. The picture assumes the feature is a number attached to a direction — "how much of *cat* is in this token" — so that the state is a sparse sum of numbers times vectors. A periodic quantity does not fit that picture. The day of the week is not a number that varies along one axis; Monday is not "more" of anything than Sunday. What varies is an angle, and an angle needs two coordinates: writing the day as $(\cos(2\pi a/7), \sin(2\pi a/7))$ for day $a$, the values of the feature fill a circle, and every direction meets the circle.

That is why such a feature is called *irreducible*. A one-dimensional feature has a direction along which it is zero and a direction along which it varies; a feature whose values fill a circle has neither, under any rotation: every projection takes an interval of values, so no part of the distribution is a product of independent parts, and no direction is zero on a positive part of the circle while another coordinate varies, so no part is a mixture with a lower-dimensional part ([[engels2024not]], Definitions 1 and 2). The definition is about the distribution of the values, not about the mechanism: a circle of values does not by itself say that the model computes with the angle. What makes it a feature of the model rather than of the reader is the intervention — replacing the model's projection of a hidden state onto the circle by the point of the circle for another day, and setting the rest of the activation to its average, changes the model's answer to "two days from Monday is" ([[engels2024not]], Section 5.1).

There is a computational reason for the circle, and it is older than the language models. A transformer trained on [[Modular arithmetic tasks|modular arithmetic]] represents residues by sines and cosines and computes with the trigonometric addition formulas, a "clock" algorithm ([[nanda2023progress]]; [[liu2022towards]]), and the circle is exactly what such a representation looks like. What [[engels2024not]] add is that the same geometry appears in language models trained on text, for concepts whose values are genuinely periodic — days, months, years — and that the models appear to use it: the calendar questions are modular arithmetic in disguise, and the circular subspace carries the answer. Mistral 7B and Llama 3 8B answer the calendar questions and the interventions on the circular subspace change their answers, while GPT-2 has the circles without using them ([[engels2024not]], Table 1).

## The smallest model that shows it

The smallest case is a single feature and one plane. Take the seven days as the feature $g$, mapping a day token to its angle on the circle of radius one:

$$g(a) = \bigl(\cos(2\pi a/7),\, \sin(2\pi a/7)\bigr), \qquad a \in \{0, 1, \dots, 6\}.$$

The values are seven points at the vertices of a regular heptagon, and the distribution the input distribution induces is uniform over them. No rotation makes the two coordinates independent: every line through the centre meets the circle, so for any direction the projection takes all seven values, and a rotation that made the coordinates independent would make one of them constant on a set of positive measure, which a projection of the circle is not. No rotation makes the distribution a mixture with a part at zero either: for every direction, the projection is zero only at the two points of the circle orthogonal to it, a set of measure zero among the seven vertices, so there is no positive-measure event on which one coordinate is zero while the other varies ([[engels2024not]], Definition 2). The feature is irreducible, and its dimension is two.

The dictionary side of the same picture is the toy experiment of [[engels2024not]]'s Appendix D: a sparse autoencoder trained on points uniform on the unit circle in $\mathbb{R}^2$. With two dictionary elements the autoencoder must use both on every input and shifts the circle so that it is centred at the origin; with ten, the elements spread out around the circle, close together, and only a subset is active on each input. The sparsity penalty is what spreads the circle: a two-vector solution reconstructs the feature but fires two latents on every input, and the penalty prefers many elements that each fire rarely ([[engels2024not]], Section 4). The same geometry is a theorem rather than a toy when the feature is a whole slice of directions, as [[Covering a multi-dimensional feature with few active decoder directions requires many atoms]] below makes precise.

## Formal statement

The definition of the object is the entry point. A feature is a function from a subset of the input space into $\mathbb{R}^D$; it is reducible when an affine transformation of its distribution is a product or a mixture with a part at zero, and irreducible when it is not.

![[Irreducible multi-dimensional feature]]

The hypothesis that the representations of a language model are built from such features, in place of one-dimensional features, is a conjecture: the hidden states are a sparse sum of low-dimensional irreducible features carried by pairwise almost-orthogonal subspaces, a stricter form of the one-dimensional [[Superposition]].

![[Multi-dimensional superposition hypothesis]]

The first consequence for [[Sparse autoencoders|sparse autoencoders]] is geometric. Let the feature lie on a slice of directions of dimension $D_i \ge 2$ — the condition of [[Multi-dimensional feature supported on a spherical slice]] — and let a co-activation budget of $k$ directions be active on any input. Covering the slice within error $\varepsilon$ needs many atoms when $k < D_i$, and a basis of $D_i$ atoms suffices, with zero error, once $k$ reaches $D_i$.

![[Covering a multi-dimensional feature with few active decoder directions requires many atoms]]

The second consequence is about the objective rather than the geometry. Even when a basis reconstructs the feature exactly, adding any non-basis unit direction inside the subspace strictly lowers the $\ell_1$-regularized population risk, for inputs drawn uniformly from the sphere of the subspace. The preference for splitting is in the penalty itself, not in the reconstruction.

![[Adding a non-basis decoder direction lowers the L1 population risk of a multi-dimensional feature]]

The two theorems are about a single feature in isolation, with the codes optimized for each input and inputs uniform on a sphere of the feature subspace; neither says what training on real activations reaches, and the source says so in its conclusion ([[dalili2026subspace]], Section 7).

## Evidence and limits

The evidence that the features exist in trained models is the sparse-autoencoder search of [[engels2024not]]: cluster the dictionary elements by cosine similarity, reconstruct the activations through each cluster, and test the projected point cloud for irreducibility with the two indices of Definition 3 — the separability index, the minimum mutual information between the parts over all rotations, and the source's `epsilon`-mixture index, the largest fraction of the active inputs a projection puts within a band of zero.

![[GPT-2 represents days, months and years on circles]]

![[Mistral 7B represents days and months on circles]]

In GPT-2 the days, the months and the years of the twentieth century score among the most irreducible of the clusters on both indices, with the circle in the second and third principal components and an intensity direction as the radius — a cone rather than a circle ([[engels2024not]], Section 4). In Mistral 7B the same happens for the days and the months at layer 8. Across all models and tasks, early-layer interventions on the circular subspace — replacing the model's projection onto it by the point of the circle of another day and averaging out the rest of the activation — have almost the same effect as patching the entire layer, and are usually better than patching the top PCA dimensions from the clean problem ([[engels2024not]], Section 5.1). Sweeping the intervention over a grid of points inside the circle rather than on it, on Mistral layer 5, shows the answer follows the angle, and the paper concludes that Mistral treats the circle as a multi-dimensional representation with the day encoded in the angle ([[engels2024not]], Section 5.1). The continuity test maps "very early on Monday" and "very late on Monday" to places between Monday and the neighbouring weekday along the circle, so the representation is continuous between the tokens ([[engels2024not]], Section 5.3).

The limits are the source's own, and they are real. The calendar tasks are the test of use, and they cut both ways: Mistral 7B and Llama 3 8B answer them well — 31/49 and 29/49 on weekdays, 125/144 and 143/144 on months — while GPT-2 has the circles and gets 8/49 and 10/144, at trivial accuracy; the circle is present in GPT-2 without being used there ([[engels2024not]], Table 1). The definitions of irreducibility are statistical, not intervention-based, and had to be relaxed to indices that return a degree of reducibility; the source says its findings are preliminary evidence for [[Multi-dimensional superposition hypothesis]] and that it is unclear whether the hypothesis is the best description of the representations models use ([[engels2024not]], Section 6). The search itself found few interpretable multi-dimensional features — the source lists four possible reasons, from failed interpretation to few such features existing, among them that most multi-dimensional features may lie in dimensions higher than two — and its irreducibility tests are developed for two-dimensional clusters.

The theory side is a proof about a single feature on a spherical slice, not a measurement. [[dalili2026subspace]] say in their own conclusion that the covering bound requires a co-activation budget below the feature dimension, that the $\ell_1$ risk result with optimal codes does not establish that TopK training converges to a fragmented dictionary, and that the recovery theorem is at population optima under uniform spherical sampling ([[dalili2026subspace]], Section 7). The experiments of the same paper support the direction of the theory rather than its exact claims: its subspace-aware autoencoder, which gives each feature a learned subspace with group sparsity, reduces mean and full absorption on Mistral-7B from 66.1% to 25.9% and from 17.0% to 4.4% against the published Mistral SAE, has the lowest full absorption on GPT-2 at 8.7% against 21.4% for the best vector baseline, and predicts the member of a concept family more accurately at the same budget of six decoder columns, 86.2% against 68.9% ([[dalili2026subspace]], Section 6).

A different explanation of the same pictures comes from [[prieto2026from]], and it is a limit on reading a circle as evidence of a multi-dimensional feature. Their synthetic months data is twelve binary features with cyclic covariance; a tied-weight autoencoder with a ReLU in the decoder recovers the circular principal-component geometry at a very tight bottleneck and switches to antipodal pairs — [[Non-linear superposition|non-linear superposition]] — at wider ones, and the same cyclic geometry appears in the month words of WikiText bag-of-words data ([[prieto2026from]], Sections 3.2 and 4). But the paper distinguishes this correlation-driven structure from *value-coding*: in modular addition and in a map of relative positions of cities, with no correlations in the data at all, models learn sines and cosines or coordinates as linear codes and the circle or the map appears when the representation is projected onto those directions — geometry without superposition ([[prieto2026from]], Section 5). [[prieto2026from]] show value-coding structures exist even in the absence of superposition (Section 5), and leave disentangling value-coding and correlation-driven geometry in real models to future work.

## Relation to other ideas

The page [[Linear representation hypothesis]] states the hypothesis this page's features argue against: that every concept is a direction. [[engels2024not]] call their features "linear" in that they lie in a low-dimensional linear subspace and "non-linear" only in that the subspace is not one-dimensional, so what the circles contradict is the one-dimensionality of the hypothesis, not that features are representable at all. The [[Multi-dimensional superposition hypothesis]] is the corresponding statement about storage: sparse sums of almost-orthogonal subspaces rather than almost-orthogonal directions, and stricter, because a subspace decomposition is also a direction decomposition ([[engels2024not]], Section 3.2).

The link to [[Superposition]] runs through the dictionary. [[elhage2022superposition]] pack almost-orthogonal directions; the packing question for subspaces is answered by [[engels2024not]]'s Appendix A, which shows exponentially many $\delta_{\mathrm{orth}}$-orthogonal subspaces can be packed, so the multi-dimensional form is not ruled out by capacity. The consequence for practice is [[Feature splitting and absorption|feature splitting]]: the geometry of the covering theorem says a vector dictionary covering one circle needs many atoms, and the risk theorem says the $\ell_1$ objective prefers them, which is the mechanism the open problem [[Feature splitting with dictionary size]] asks to predict from the activation distribution. The subspace-aware design of [[dalili2026subspace]] is one answer: sparsity at the level of the subspace, with the coordinates inside it free.

The circles of language models rhyme with the circles of toy models. A transformer on [[Modular arithmetic tasks|modular addition]] represents residues on circles and computes with them through the trigonometric identities ([[nanda2023progress]]; [[liu2022towards]]), and the calendar representations of [[engels2024not]] are circular features in models trained on text; [[prieto2026from]] read the toy-model circles as value-coding, linear codes of computed quantities, which is a warning about the reading but not about the geometry. Whether the features a sparse autoencoder finds are the right units when some of them are subspaces is the question [[engels2024not]] leave open: whether individual SAE features are appropriate mediators for understanding model computation if some features are in fact multi-dimensional.