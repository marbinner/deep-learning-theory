---
type: concept
summary: "The residual stream of a transformer trained on a hidden Markov process represents the observer's belief over the hidden states."
home: "[[Interpretability]]"
prerequisites: ["[[Linear representation hypothesis]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A transformer trained only to predict the next token of a data-generating hidden Markov process represents, in its residual stream, the observer's belief over the process's hidden states: a linear map of the activations recovers the geometry of the belief simplex, including the parts of the belief that the next-token prediction does not determine.

**Belief-state geometry** is the geometric structure of the set of [[Belief state|belief states]] of a data-generating process, and the claim that a trained transformer's residual stream carries it. The belief state of a token sequence is the observer's probability distribution over the hidden states of the process, updated by Bayes' rule as tokens arrive; the [[Mixed-state presentation]] is the computational structure this updating forms, and its belief states, arranged as points of the probability simplex over the hidden states, give the process its belief state geometry. [[shai2024belief]] show that a transformer trained on next-token prediction of data from such a process linearly represents this geometry in its residual stream: a regression of the exact belief states on the activations recovers the fractal simplex structure, and on a process many of whose belief states are degenerate in their next-token predictions the geometry is recoverable only from the concatenation of the layers' residual streams. [[piotrowski2025constrained]] go one step further for a single-layer transformer: they argue that, given what an attention head can access, the best a single attention layer can do is the constrained version of the Bayesian belief update that is the best parallel approximation the architecture allows, and relate that equation to the layer's computation by an ansatz checked against the trained layer. The evidence is empirical and the processes are small — three to five hidden states — and the ground truth is known exactly, so the geometry of the activations can be compared with the geometry the process induces.

```figure
id: belief-geometry-affine-map
title: An affine map matches residual-stream activations to the belief simplex
about: A schematic of the article's claim that a linear map of residual-stream activations recovers the geometry of the belief simplex. The three dots on the left are residual-stream activations *a* in a 2D subspace of the final residual stream, the three dots inside the triangle are ground-truth belief states *β* in the probability simplex over the hidden states, and the arrow is the affine regression from activations to belief states that matches the geometry of the activations to the geometry of the belief simplex. The lead and [[A transformer trained on Mess3 data linearly represents the fractal belief geometry in its final residual stream]] say this.
frame: -1 .. 11.5 | 0 .. 4
dot: (1, 0.9) | *a*, residual stream | below
dot: (3.8, 0.9) | | 
dot: (2.4, 2.6) | | 
region: (6, 0.5) (10, 0.5) (8, 3.5) | belief simplex | grey
dot: (6.55, 0.8) | | 
dot: (9.45, 0.8) | *β* | above
dot: (8, 2.9) | | 
arrow: (4.3, 1.2) (5.5, 1.2) | affine regression | above
```

## Intuition

A hidden Markov process generates tokens by moving among hidden states, and the tokens alone do not say where the process is: after every prefix there is a whole distribution over the hidden states, and the optimal predictor has to carry it. That distribution is the belief state, and the way it changes as tokens arrive — Bayes' rule on the token-labeled transition matrices — is the recursive computation the [[Mixed-state presentation]] describes. The belief state is more than the next-token distribution: it fixes a probability density over every possible future, and distinct belief states can share the same next-token distribution ([[shai2024belief]], Section 2.2). The source argues that a model trained only to predict the next token still needs to keep these distinctions: any distinction in the distributions over the entire future may eventually imply distinct next-token distributions at some point, so discarding it would compromise the model's ability to predict the distant future ([[shai2024belief]], Section 4.1).

The belief states of a process do not fill the simplex arbitrarily. They are the points the tokens can induce, and for the [[Mess3 process]] — three hidden states, one preferred token each — the ground-truth geometry of the induced points has, as the source says, intricate fractal structure in the $2$-simplex ([[shai2024belief]], Section 3.1, Figure 5B). The source calls the fractal structure of the ground-truth MSP a highly non-trivial test of its prediction, and reads the match it finds as strong evidence that the transformer learned the geometry of the belief states ([[shai2024belief]], Section 3.1).

What a transformer can do with this geometry is another question. The Bayesian update is recursive — the belief after token $t$ depends on the belief before it — while attention computes in parallel. [[piotrowski2025constrained]] show how the architecture bridges the gap: a single attention layer cannot multiply transition matrices along the whole history, but it can sum, independently from each preceding token, the correction that the token's occurrence implies, which is the best parallel approximation to the recursion. The learned weights and vectors of the layer are then readable as this constrained update: the geometry of the intermediate representations is a signature of the architecture bending the Bayesian ideal into its parallel form.

## The smallest model that shows it

The setting is small enough to describe completely. The data are sequences from the [[Mess3 process]], an [[Edge-emitting hidden Markov model]] with three hidden states over the tokens $\{\texttt{A}, \texttt{B}, \texttt{C}\}$ whose token-labeled transition matrices are given, so that the exact belief state of every input sequence can be computed; the data are stationary, and each batch draws sequences from the stationary distribution of the initial hidden state. The model is a four-layer, single-head transformer with a $64$-dimensional residual stream, head dimension $8$, MLP dimension $256$, context length $10$, trained by next-token prediction with SGD at learning rate $0.01$ for about a million epochs on batches of $64$ sequences ([[shai2024belief]], Appendix A). The regression of [[A residual-stream regression recovers the belief state]] then fits the affine map from the residual activations to the exact belief states.

Three measurements make the case, the first two reported in [[shai2024belief]] and the third in [[piotrowski2025constrained]]. First, a $2$-dimensional subspace of the final-layer residual stream matches the fractal geometry of the Mess3 belief simplex (Figure 5C), and the match survives controls: the simplex structure emerges gradually over training, a regression trained on $20\%$ of the input-activation pairs still recovers the geometry on the held-out $80\%$, and a regression with shuffled input-point correspondences collapses to the centre of the simplex (Figure 6). Second, on the [[RRXOR process]] — five hidden states over $\{0, 1\}$, many of whose $36$ belief states are degenerate in their next-token predictions — the belief geometry is not in any single layer but in the concatenation of all of them, and the represented distances match the ground-truth belief distances ($R^2 = 0.95$) rather than the next-token distances ($R^2 = 0.31$). Third, [[piotrowski2025constrained]] interpret the first attention layer of a single-layer transformer trained on their parametrized Mess3 family — emission preference $\alpha$, state persistence $x$ — as running a constrained belief update, whose form the intermediate representations match in the central range of the emission parameter.

## Formal statement

The statements are empirical findings and one derivation, not theorems about trained networks: each reports a fit or a measurement on models trained on a known process, and the constrained update is derived for the architecture and then checked against the trained layer.

The first says that the Mess3-trained transformer's final residual stream carries the fractal belief geometry, with the controls the source ran to make sure the results were not artifacts.

![[A transformer trained on Mess3 data linearly represents the fractal belief geometry in its final residual stream]]

The second says that when many of the belief states are degenerate in their next-token predictions, the geometry is carried across the layers rather than in any one of them, and is not a restatement of the next-token predictions.

![[A transformer trained on RRXOR data represents its belief geometry only across the layers, not in any one]]

The third says that, under the ansatz that the first attention layer of a single-layer transformer implements the constrained belief update — the stationary belief plus independent corrections from each preceding token — the intermediate representations match the equation in the central range of the emission parameter.

![[The first attention layer of a transformer trained on Mess3 data runs a constrained belief update in the belief simplex]]

## Evidence and limits

The evidence is a set of fits and controls on small trained models, with the ground truth known exactly.

- **The controls are real.** The simplex structure emerges over training rather than coming with the architecture; a regression trained on a fifth of the data still reproduces the geometry on the rest with similar mean squared error; the shuffled regression collapses to the simplex centre, so the fractal appearance is not an artifact of projecting high-dimensional data onto a chosen shape; and a more faithful belief representation corresponds to a lower cross-entropy loss (Figure S2) ([[shai2024belief]], Section 3.1). The result holds for the activations after the final layer norm as well (footnote 3, Figure S1).
- **The representation is not the computation.** A regression says the belief state is decodable from the activations, not that the model computes the Bayes update; the source says so itself and leaves the circuit question open (Section 4.4). [[piotrowski2025constrained]] show for a single-layer transformer that the first attention layer's weights and activations are readable as a constrained belief update, an approximation that deviates from the unconstrained Bayesian ideal, and the primary analysis is of one layer and of the Mess3 class.
- **The processes are small.** Three to five hidden states, vocabularies of two or three tokens, and the comparison is to the belief simplex of the known ground-truth process (Section 4.4). The source expects the framework to extend to non-stationary and non-ergodic processes, and says that validating it where the ground-truth MSP cannot be computed — large minimal generating structures and long context windows — will need new methods.
- **A hand-built model does not show the representation.** The source reports that recent work constructed a transformer by hand that perfectly solves RRXOR with the belief geometry not linearly represented, and reads the linear representation found by training as a non-trivial empirical finding ([[shai2024belief]], Section 4.1).
- **The constrained update matches in a range.** The match between the constrained update and the intermediate geometry holds in the central range of the emission parameter $\alpha \in [0.2, 0.6]$, with deviations growing outside it and no complete characterisation of how they scale ([[piotrowski2025constrained]], Section 4.3).

## Relation to other ideas

The belief state is the minimal sufficient statistic of the past for predicting the future, as computational mechanics shows ([[shai2024belief]], Appendix A.2); the regression's target is the exact belief state computed from the process's transition matrices.

The regression is a linear regression with a known target and a linear decoder, and the shuffle control preserves the fractal shape while shuffling the input-point correspondences and collapses its output to the simplex centre, showing that the fractal appearance is not an artifact of projecting high-dimensional data onto a chosen shape. What the regression does not show — that the model uses the belief state — the source itself leaves open ([[shai2024belief]], Section 4.4), and [[piotrowski2025constrained]] read the first attention layer's weights as the constrained update for single-layer transformers trained on Mess3 data.

The spread of the geometry across the layers connects to the computational-mechanics claim, which the source cites through Corollary 2 of Shalizi and Crutchfield (2001): for a recurrent network to predict as well as possible, all the information about the past needed to predict the entire future must be present in its latent state; the source says the implication for feedforward networks like transformers is much less obvious, but that it motivates the hypothesis that the information must be present across the layers of each position's residual stream, and reads its RRXOR result as supporting that hypothesis ([[shai2024belief]], Section 4.1).

What remains open is whether the picture reaches beyond small known processes: non-stationary data, processes with no finite generating model, and language models trained on text, where the hidden states are not known and the belief state cannot be computed exactly. [[piotrowski2025constrained]] state the extension to large language models trained on natural text as an expectation, and [[shai2024belief]] leaves the empirical validation for non-stationary and non-ergodic processes to future work (Section 4.4).