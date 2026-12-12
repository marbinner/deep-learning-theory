---
type: concept
summary: "The proposal that layers compress away input information irrelevant to the label, and the dispute over whether they do."
aliases: [IB]
home: "[[Feature learning]]"
prerequisites: ["[[Information theory basics]]", "[[Multilayer perceptron]]"]
frameworks: []
models: []
explains: []
status: contested
review: draft
---

> [!claim]
> A good representation should keep the information an input carries about the label and discard the rest; whether the layers of a trained network do this, and whether the compression seen in the information plane is the information-theoretic one, is disputed.

The **information bottleneck** is a principle for choosing a representation of an input. Given an input $A$ and a label $Y$, it asks for a representation $Z$ of $A$ that keeps as much as possible of the information $A$ carries about $Y$ while keeping as little as possible of the rest of $A$. The trade-off between these two quantities is the information bottleneck objective, and the proposal that motivated a large literature is that a deep network trained on a classification task moves its layers along this trade-off: first fitting the labels, then compressing the input ([[tishby2015deep]]; [[shwartz2017opening]]). The proposal is attractive because it would explain both why a network generalizes and why depth helps. It is contested because the quantities it names are hard to estimate in a deterministic network, and because later work has found that the layerwise trade-off is not forced in a setting as ordinary as a classifier that makes no training error.

## Intuition

The starting point is the observation that most of an input is irrelevant to its label. A photograph of a dog contains the pose of every hair, the background and the lighting, and a classifier that predicts the breed needs none of this. A representation that kept all of $A$ would be as complex as the input itself; one that kept only the part that predicts $Y$ would be both simpler and, the argument goes, better at generalizing.

The information bottleneck makes "the part that predicts $Y$" precise. Two numbers describe a representation $Z$: the mutual information $\mathrm{I}(A;Z)$ between the input and the representation, which measures how much of the input it keeps, and the mutual information $\mathrm{I}(Z;Y)$ between the representation and the label, which measures how well it predicts. The information plane is the plane of these two coordinates, and the information bottleneck curve is the largest $\mathrm{I}(Z;Y)$ attainable at each value of $\mathrm{I}(A;Z)$. A representation on the curve is optimal for some trade-off between the two, and the curve is a property of the joint distribution of $A$ and $Y$ alone, not of a network ([[Information bottleneck objective]]).

A feed-forward network supplies a sequence of representations, one per layer, and the data processing inequality orders them. Information about the label can only be lost as the input passes through the layers, and a layer that keeps less of the input than the one before it is compressing. If the layers of a trained network end up near the curve, the network has found a representation that is efficient in the information-theoretic sense ([[shwartz2017opening]]). The question that the literature argues about is whether this is what training actually does.

## The smallest model that shows it

The smallest setting in which the trade-off is visible is a single stochastic map from an input to a representation. Let the input take finitely many values and let the representation be obtained by a conditional distribution: the map may copy the input, may merge several input values into one representation value, or may be random. Every choice of that conditional distribution places the representation at some point in the information plane, and for each value of the trade-off parameter the objective selects a point on the curve — one point per value only when the curve is strictly concave, which fails when the label is a deterministic function of the input ([[The information bottleneck has trivial optima when the label is deterministic]]). The optimal maps satisfy a set of self-consistent equations ([[tishby1999information]]), and a representation that lies on the curve is one for which no other map gives more information about the label at the same rate.

A network of two layers is the smallest model in which the sequence matters. Write the input-to-first-layer map and the first-layer-to-second-layer map as two conditional distributions. Then the chain $Y \to A \to Z_1 \to Z_2 \to \hat Y$ holds, and the data processing inequality gives

$$\mathrm{I}(Y;Z_1) \ge \mathrm{I}(Y;Z_2), \qquad \mathrm{I}(A;Z_1) \ge \mathrm{I}(A;Z_2).$$

The first inequality is what the information bottleneck proposal wants training to exploit: a second layer may lower $\mathrm{I}(A;Z_2)$ relative to $\mathrm{I}(A;Z_1)$ and thereby compress, but it cannot raise the information about the label. Nothing in the inequality says that a trained network will lower the input information, or that doing so helps generalization; those are separate claims, and the statements below are about them.

## Formal statement

The objective itself is a definition, not a claim about networks. It is the quantity that the rest of the page measures and disputes.

![[Information bottleneck objective]]

The first theorem is the ordering that any layered network inherits from the data processing inequality. It holds for every data distribution, target, initialization, objective and algorithm, and it is the reason a layerwise information path is monotone in the label coordinate.

![[Label information cannot increase along the layers]]

The empirical proposal is that training a network produces not one point but a path with two phases. In the small tanh networks of the experiments below, the layers first raise their information about the label and then, for much longer, lower their information about the input; with the smallest training sample the paper also reports a fall in the information about the label.

![[Training has a fitting phase and a compression phase in the information plane]]

The two theorems of Kolchinsky, Tracey and Van Kuyk are the precise form of the objection. The first says that when the label is a deterministic function of the input, the information bottleneck curve is piecewise linear and every point on its increasing part has a trivial representation, a mixture of a constant and a copy of the label. Optimality in the information bottleneck sense therefore does not by itself select a useful compression.

![[The information bottleneck has trivial optima when the label is deterministic]]

The second says that a classifier which makes no training error cannot show a strict trade-off between compression and prediction across its layers: every layer carries the full entropy of the label, and the layers can differ only in how much information about the input they retain.

![[A zero-error classifier cannot trade prediction for compression across layers]]

## Evidence and limits

The evidence for the two-phase path comes from small, controlled experiments. Shwartz-Ziv and Tishby trained fully connected tanh networks — up to seven hidden layers of widths 12-10-7-5-4-3-2, and widths 12-10-8-6-4-2 for the 5%, 45% and 85% runs of Figure 3 — on a synthetic binary task with 4096 input patterns, estimated the mutual information of each layer by binning its activations into 30 intervals, and averaged over 50 random initializations and training samples of 5%, 45% and 85% of the patterns. They report the fitting phase and the compression phase for these three sample sizes, and also on a non-symmetric committee machine (Sections 3.4 and 4 of [[shwartz2017opening]]). A further experiment with six hidden layers varied the sample size from 3% to 85% and reported where the layers converge (Section 3.9). The authors themselves write that the behaviour "should be verified on larger problems" (Section 3.4).

The evidence against reading the path as information-theoretic compression is of three kinds. First, the mutual information of a deterministic layer with a continuous input is infinite, or equal to the entropy of the empirical input distribution, so an estimate from binning or from kernel density is measuring the geometry of the representation rather than a finite mutual information ([[geiger2021information]], Section II). Second, the estimates depend on the bin size and on the activation function: Geiger's review reports compression in networks with saturating tanh activations but often not in networks with ReLU activations, and reports that estimates from different estimators are not directly comparable (Sections II, III and V-B). Third, the link between compression and generalization is not established: the review finds the evidence for a causal link weaker than the evidence against it (Abstract and Section I).

The deterministic case gives a sharper limit. If every input has one label and the classifier makes no training error, the layers cannot trade prediction for compression: [[A zero-error classifier cannot trade prediction for compression across layers]] shows that all of them carry the entropy of the label, so any compression is a change in the input coordinate alone. And even where the information bottleneck curve is well defined, [[The information bottleneck has trivial optima when the label is deterministic]] shows that every point of the curve has a trivial representation, so lying on the curve is not evidence that a representation is useful.

The page does not settle the question, and the one setting in which the cited review reports exact mutual information for a stochastic network — a stochastic binary network with discrete units — shows no compression phase at all ([[geiger2021information]], Section V-A). The experiments above use a deliberately noisy label rule; Kolchinsky et al. show their caveats for a label that is a deterministic function of the input and, in Appendix C, for one that is a small perturbation away from being deterministic, so a noisy rule is not automatically outside their scope. No figure of the wiki plots an information plane, so the page shows none; the numbers above are the ones the cited experiments report.

## Relation to other ideas

The information bottleneck is one of several attempts to explain what a representation should contain. [[Compression bounds]] approach generalization from the number of bits needed to describe a model, and share the intuition that a shorter description generalizes better, but they bound the test error by a description length rather than by a layerwise mutual information. [[Minimum description length]] makes the same trade-off between the length of a description and the data it explains, without the label-conditional form of the bottleneck.

The empirical picture is related to [[Dimensional collapse]] and [[Neural collapse]]: the geometric compression that Geiger's review distinguishes from information-theoretic compression is a shrinking or clustering of the latent representation, and those pages describe related changes in the geometry of trained features. [[Representational similarity]] asks whether separately trained networks arrive at the same representation, a question the information bottleneck does not address. Within [[Feature learning]], the information bottleneck is the information-theoretic member of the family that asks what a layer should keep, alongside the geometric and the optimization-based accounts.

Two limits of the analogy are worth stating. The information bottleneck is a statement about a joint distribution and a representation, not about the parameters of a network, so two networks with the same layerwise information may have entirely different weights. And the curve is an optimum over all representations, while training is a local stochastic process; an observation that a trained layer lies near the curve is evidence about that run, not a derivation that training optimizes the objective.