---
type: concept
summary: "The conjecture that models trained on different data and modalities converge to a shared representation of the world that generates the data."
home: "[[Feature learning]]"
prerequisites: []
frameworks: []
models: ["[[Deep linear network]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> Models trained on different data and in different modalities, as they grow in size, data and task diversity, converge toward a shared representation of the underlying reality that generates their data — the platonic representation. Alignment between representations is measured and does grow with competence, but the measured alignment is partial, and only an idealized linear model has a proved version of the convergence.

**The platonic representation hypothesis** is the conjecture that representation learning has an endpoint: that the vector embeddings of different models, trained on different data, different objectives and different data modalities, all derive from one underlying reality $Z$ and therefore become aligned with each other as the models grow ([[huh2024platonic]], Figure 1). The name comes from Plato's Allegory of the Cave: the training data are shadows on the cave wall, and the hypothesis says that models are recovering ever better representations of the actual world outside the cave. The source relates the hypothesis to "convergent realism" in the philosophy of science — that science is converging on truth — and to arguments in the representation-learning literature ([[huh2024platonic]], Section 1). The conjecture is a position, not a theorem: the evidence for it is measured alignment, and the strongest positive result is [[Every layer of an embedded deep linear network trained by SGD is perfectly aligned|a theorem]] in an idealized model of two networks trained on invertible views of one dataset ([[ziyin2025proof]], Theorem 1).

## Intuition

Two models that never saw each other's data can nevertheless measure the world the same way. An image and its caption are two projections of one underlying reality, and a model of the image and a model of the caption each statistically model that reality; the source's hypothesis is that as models are trained on more data and for more tasks, their embeddings capture more of it and so the alignment between them increases toward a convergent point as a function of scale ([[huh2024platonic]], Section 1).

The intuition has a measurement behind it. Alignment between representations is measured by comparing the similarity structure each induces on the data: the [[Representational similarity matrix|representational similarity matrix]] of a layer's activations, and indexes built on it such as [[Centered kernel alignment (definition)|centered kernel alignment]]. Across modalities the comparison needs paired data — images and captions of the same events — and on such pairs the measured alignment between language models and vision models grows as language-modeling score grows ([[huh2024platonic]], Section 2.3). What the hypothesis adds to the measurements is the claim that the growth has an endpoint: that the alignment is convergence toward a statistical model of the underlying world, not a coincidence of the models that happen to have been built ([[huh2024platonic]], Sections 1 and 4).

The source names three mechanisms that could drive the convergence, and proposes rather than tests each ([[huh2024platonic]], Section 3): the **capacity hypothesis**, that larger hypothesis spaces are more likely to cover the optimal representation; the **multitask scaling hypothesis**, that every data point and every task constrains the representation, so more data and more tasks leave a smaller set of good solutions; and the **simplicity bias hypothesis**, that "one key factor might be simplicity bias", so that larger models fit the data with the simplest function available among their solutions.

## The smallest model that shows it

The smallest setting in which the hypothesis can be proved exactly is two [[Deep linear network|deep linear networks]], each wrapped between two frozen invertible matrices, trained on two invertible views of one dataset. A network of this form, an **[[Embedded deep linear network|embedded deep linear network]]**, computes $M_{\mathrm{out}} W^{(D)} \cdots W^{(1)} M_{\mathrm{in}} x$: the trainable product of weight matrices is a deep linear network, and the frozen matrices $M_{\mathrm{in}}$ and $M_{\mathrm{out}}$ stand for the layers before and after the block under study, which differ from one network to the next. The two networks are trained on two invertible views of one dataset, with the same labels — two modalities of one event, in the source's own reading ([[ziyin2025proof]], Section 2).

The labels are a linear map of the input plus noise with a full-rank covariance, and the loss is the squared loss. The training problem has a symmetry that explains why the result is not trivial: the product of two adjacent trainable layers can be replaced by the product of any invertible matrix with its inverse without changing the loss, so almost every global minimum of the loss is *not* aligned — the transformation breaks the alignment of two layers while keeping the loss fixed ([[ziyin2025proof]], Section 3). What selects the aligned minima is the implicit regularization of stochastic gradient descent: training at a finite learning rate is equivalent to minimizing the loss plus the expected squared gradient norm, the "entropy" of the source, and in the limit of a small learning rate the aligned minima are exactly those that minimize that entropy. Among the global minima, the one that stochastic gradient descent selects is the perfectly aligned one, for any widths no smaller than the rank of the target map, and whatever the depths, initializations, frozen matrices and view matrices — [[Every layer of an embedded deep linear network trained by SGD is perfectly aligned|the theorem]] below.

## Formal statement

The hypothesis itself is stated as a conjecture: models of different architectures, objectives and modalities converge to a shared representation of the underlying reality as they scale.

![[The platonic representation hypothesis (conjecture)]]

The conjecture's strongest form has a proved version in the embedded deep linear network. Perfect alignment means that two layers measure the distance between every pair of their inputs the same way, up to one constant; when every pair of layers of two networks is perfectly aligned, the two networks satisfy the perfect platonic representation hypothesis.

![[Perfect layer alignment]]

The two ingredients of the setting are the network and the data it sees:

![[Embedded deep linear network]]

![[One dataset seen through two invertible transforms]]

Under those conditions, stochastic gradient descent at any global minimum of the entropic loss — the training loss plus the expected squared gradient norm, the minima the source's Equation 13 picks out — makes every pair of layers of the two networks perfectly aligned, within each network and across the two:

![[Every layer of an embedded deep linear network trained by SGD is perfectly aligned]]

The source reads the theorem's third part — the alignment across the two networks — as the perfect platonic representation hypothesis, and the first two parts as following from it ([[ziyin2025proof]], Section 2). The theorem's setting is idealized in ways the discussion below names: linear layers, a linear target with additive noise, the squared loss, and stochastic gradient descent whose leading effect is captured by the expected squared gradient norm.

## Evidence and limits

The evidence for the conjecture is measured alignment, and the source is careful about what the measurements do and do not show.

The first piece of evidence is that alignment grows with competence. Among $78$ vision models trained with varying architectures, objectives and datasets, the models with better transfer performance on the Visual Task Adaptation Benchmark have more similar representations to each other, measured by mutual nearest-neighbour alignment on [[Places365|Places-365]]: "all strong models are alike, each weak model is weak in its own way" ([[huh2024platonic]], Section 2.2, Figure 2).

![[Vision models that transfer better are more similar to each other]]

The second piece is the cross-modal one: on paired Wikipedia images and captions, the alignment between a language model and a vision model grows linearly with the language model's language-modeling score, measured as one minus bits-per-byte over OpenWebText.

![[Larger language models align more with larger vision models]]

The third piece is the chess one: on chess, a domain with a ground-truth value to score every model against, models trained with human imitation, self-play and distillation share internal representations of the board far more than with the raw board ([[litman2026all]], Section 5) — above-baseline similarity, not identity, and with several models sharing training data or lineage (Section 6). Seven public chess models have a middle-layer mutual nearest-neighbour alignment score above the raw-board baseline in 20 of the 21 pairs, including a convolutional network set against a square-token transformer and against a transformer that reads the position as text.

![[Chess model representations converge in middle layers]]

A single learned linear map stitches the early layers of one chess model into the late layers of another, and the stitched hybrid plays close to as well as its weaker parent: the median stitched hybrid loses only 0.05 more points per move than its weaker parent, and the convolutional Leela CNN stitches well into the transformer Leela T82, losing 0.19 points per move against the 0.20 Leela CNN loses alone.

![[Chess model stitching preserves playing strength]]

Over training, two chess models with different architectures and training data grow increasingly aligned with each other while moving away from their untrained controls, which rules out the alternative that training makes a network grow toward any generic chess-reading network.

![[Chess models converge as they increase capability]]

The alignment the conjecture speaks of is a shared representation of the underlying reality; the alignment the theorem proves is the perfect alignment of [[Perfect layer alignment]], in which the similarity structure of one representation is a positive multiple of the other's, and the source notes that this definition corresponds to the CKA metric at its maximum ([[ziyin2025proof]], footnote 8 to Definition 1). The two are not the same measurement: the hypothesis paper tried CKA, found only a weak trend, and measured with mutual nearest-neighbour alignment instead ([[huh2024platonic]], Appendix A), and on that metric the best cross-modal alignment it reports is a score of $0.16$ against a maximum of $1$, with the authors leaving open whether that is strong alignment with the remaining gap being noise or poor alignment with major differences left ([[huh2024platonic]], Section 6). The source also lists its own counterexamples: different modalities may carry information the other never has; not all modalities are converging yet; special-purpose models may not converge at all; and the measure of alignment is itself contested ([[huh2024platonic]], Section 6).

The theorem shows what the endpoint looks like when it exists, and what breaks it. In the embedded deep linear network the perfect alignment holds at the minima that stochastic gradient descent selects, but the source suggests at least six things that break it: weight decay, gradient flow, transformations of the label, convergence to a saddle or a local minimum, data heterogeneity beyond the shared view, and the edge of stability preventing stochastic gradient descent from reaching arbitrarily sharp aligned solutions ([[ziyin2025proof]], Section 5). Gradient flow in particular does not reach the perfectly aligned minima: it conserves quantities that make its solution depend on the initialization, so two networks with different initializations do not share aligned representations ([[ziyin2025proof]], Section 5). And the theorem's setting is linear; whether linearity is necessary for perfect alignment, or only for this proof of it, the source leaves as an open problem ([[ziyin2025proof]], Section 4).

## Relation to other ideas

The hypothesis is the cross-model and cross-modal extension of [[Representational similarity]], the phenomenon that separately trained networks develop similar representations: it asks not whether two networks agree, but whether all of them do, and whether the agreement has a limit. It is also, in this wiki's framing, related to claims about what representations *are*: the [[Linear representation hypothesis]] says a concept is a direction, and [[Superposition]] says more features than dimensions are stored in almost-orthogonal directions; the platonic representation hypothesis concerns which representation the whole field converges to, not how one model encodes a concept within it. The source itself relates the hypothesis to "convergent realism" and to the "Anna Karenina scenario" of Bansal et al. (2021), that all well-performing models converge ([[huh2024platonic]], Section 1).

The mechanisms it proposes connect it to [[Simplicity bias]]: the multitask and capacity hypotheses are statements about how the solution set shrinks with data, tasks and size, and the simplicity bias hypothesis is that "one key factor might be simplicity bias", so that larger models fit the data with the simplest function available. Inside the multitask hypothesis the source cites a power law between data scale and model performance (Hestness et al., 2017).

The proved version connects it to the [[Deep linear network]] literature and to the implicit bias of stochastic gradient descent: the alignment is selected by the expected squared gradient norm, the same quantity that appears in edge-of-stability analyses, and the source's mechanism — that the entropy of stochastic gradient descent couples the global gradient to the local representation ([[ziyin2025proof]], Equation 14) — is a first-order account, in a solvable model, of what an optimizer selects among the symmetries of a loss; the source calls its entropic loss a first-order approximation of the discrete-time, stochastic SGD dynamics ([[ziyin2025proof]], Section 1).