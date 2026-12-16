---
type: concept
summary: Capacity bounds for attention layers, and how they depend on the length of the sequence.
home: "[[Generalization]]"
prerequisites: ["[[Covering numbers and metric entropy]]", "[[Rademacher complexity]]"]
frameworks: []
models: []
architectures: ["[[Transformers]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> Norm-based capacity bounds control the generalization error of transformers through the norms of their weights and tokens, with a dependence on the sequence length that is logarithmic under bounded norms and absent in covering bounds that do not depend on the sample count.

**Generalization bounds for transformers** ask how the capacity of an attention model grows with the length of the sequences it reads, and whether that growth forces the number of training examples to grow with it. [[edelman2022inductive]] bound the covering numbers of bounded-norm self-attention heads and deep transformer blocks, showing that the context length enters only through a logarithm. [[trauger2023sequence]] sharpen the analysis of single-layer and multi-layer transformers using linear covering-number bounds that do not depend on the number of sample points, arriving at bounds independent of sequence length. Both lines work with uniform norm-based bounds over a class of models.

## Intuition

A covering number measures how many functions of a class are needed so that, on a fixed finite sample, every function is approximated within a chosen error by one of them. If the logarithm of that number grows slowly with the sample and context sizes, the covering-number bound controls the empirical Rademacher complexity through Dudley's entropy integral, and a uniform Rademacher bound then gives a small generalization gap with probability at least one minus any chosen failure probability over the class ([[edelman2022inductive]], Appendix A.1). [[edelman2022inductive]] use this route with the Euclidean norm on the output vector and aggregate the covering numbers over all token positions and training sequences; the attention scores are linear in the token embeddings, and a linear class has a covering number that depends on the number of sample points only logarithmically.

![[Covering number of a function class on a sample]]

A second way to measure capacity is the pseudo-dimension, the real-valued analogue of the VC dimension: thresholding a real-valued class at every level gives binary classes, and the pseudo-dimension is the largest VC dimension among them. It is a lower-bound tool for whether a class can shatter a set of inputs. [[edelman2022inductive]] use it to show that some restriction of the norm on attention weights is necessary for a sequence-length-independent capacity bound, while [[trauger2023sequence]] instead control Rademacher complexity through Dudley's entropy integral and linear covering numbers.

![[Pseudo-dimension]]

## The smallest model that shows it

The smallest model that displays the mechanism is a single transformer self-attention head: one softmax attention over the tokens followed by a value projection and an entrywise activation, with the query-key product collapsed to one matrix and the output read at one token position. The parameter count of this head does not grow with the context length, but parameter counting alone does not bound its capacity, since a one-parameter class of thresholded oscillations already has infinite VC dimension. [[edelman2022inductive]] therefore analyze the function class directly.

![[Transformer self-attention head]]

When the value and query-key matrices have bounded norms, the log covering number of the head on any number of sequences grows only logarithmically in the context length and the number of sequences; the dependence on the norms is explicit, while the dependence on the embedding dimension is only through the hidden logarithmic factor. This is the basic bounded-norm result that the deeper analysis builds upon ([[edelman2022inductive]], Corollary 4.5).

![[A bounded-norm self-attention head has a covering number logarithmic in context length]]

In the opposite direction, when the norm of the attention matrices is left unbounded and the embedding dimension is three, the pseudo-dimension of the same kind of head grows at least as the logarithm of the context length. The source's proof constructs inputs whose token embeddings encode the bits of a position and attention weights that single out one position; an activation that separates values above and below one half then turns the output into all binary labelings of a logarithmically large set ([[edelman2022inductive]], Proposition 4.4). [[edelman2022inductive]] note that parameter counting can be misleading and show that unbounded-norm self-attention heads have pseudo-dimension growing at least logarithmically with the context length (Appendix A.3).

![[Unbounded transformer heads have pseudo-dimension logarithmic in context length]]

Adding a linear readout to a single layer and using Rademacher complexity instead of covering numbers gives a sequence-length-independent bound. [[trauger2023sequence]] peel off the readout and output matrix with norm bounds, apply the Rademacher contraction inequality to the Lipschitz activation, and bound the remaining attention class by a linear covering number that depends on the embedding dimension but not on the hidden dimension, the sample size or the number of tokens.

![[A single-layer transformer has a Rademacher complexity independent of sequence length]]

## Formal statement

For a deep transformer, [[edelman2022inductive]] compose the covering bounds layer by layer. With layer normalization keeping every token representation in the unit ball, spectral and (2,1) bounds on the layer weights, and a bounded readout vector, the log covering number of the scalar-output class is of order a depth-dependent norm factor over the square of the approximation radius, times the logarithm of the embedding dimension, sample size and context length. The exponential dependence on the number of layers can be removed when the spectral norms are bounded by one and the activation is 1-Lipschitz ([[edelman2022inductive]], Section 4.3 and Appendix A.7).

![[The covering number of a deep transformer scales logarithmically in sequence length and dimension]]

Reworking the same layer-by-layer argument around arbitrary linear covering-number bounds, [[trauger2023sequence]] obtain a multi-layer covering bound whose right-hand side has no dependence on the context length or the sample size at all; the dimensions and the layer count enter only through polylogarithmic factors and a depth-dependent norm factor. The resulting scalar-output class is covered at the same order as in the source's simplified display, with the precise expression kept in the paper ([[trauger2023sequence]], Theorem 4.2 and Corollary 4.2.1).

![[A multi-layer transformer has a covering number independent of sequence length]]

To pass from capacity to a generalization guarantee, [[edelman2022inductive]] combine a standard Rademacher uniform bound with the covering-number bound for the empirical Rademacher complexity, and specialize to a bounded Lipschitz loss and a bounded scalar function class. The resulting uniform inequality is the one applied to the transformer bounds on this page when the loss satisfies its conditions.

![[A covering-number bound implies a uniform generalization bound]]

## Evidence and limits

The upper bounds in [[edelman2022inductive]] are covering-number and uniform-convergence results for norm-bounded function classes. The paper reports synthetic experiments on learning sparse Boolean conjunctions, where the sample size needed grows logarithmically with the context length, but its theory does not assert that training finds the sparse solutions whose existence its representational section constructs; it also says that training near the statistical threshold is unstable and needs many restarts ([[edelman2022inductive]], Section 6 and Appendix C.1). The lower bound for unbounded heads is stated without the activation separating condition in the proposition, although the proof uses such a condition; the statement on this page records that condition as an assumption.

[[trauger2023sequence]] prove norm-based bounds for single-layer Rademacher complexity and multi-layer covering numbers, together with a masked-word application and a synthetic sparse-majority experiment in which the measured generalization gap shows no trend over sequence lengths from twenty to two hundred. The empirical study uses one single-layer model with two heads and embedding dimension 64 on one task, and the paper itself notes that its accuracy plateau is not explained by the theory ([[trauger2023sequence]], Sections 5 and 6). Both papers' bounds are stated for classes of models satisfying explicit norm conditions. In [[edelman2022inductive]], the uniform generalization bound of Lemma A.5 carries an unspecified constant (Appendix A.1), and the deep-transformer covering-number bound of Theorem 4.7 hides constants and logarithmic factors in its order notation. In [[trauger2023sequence]], Corollary 4.2.1 first displays a precise expression and then gives a simplified form obtained after ignoring polylogarithmic terms and constants (Section 4.3).

## Relation to other ideas

The results belong to the broader program of [[Norm-based generalization bounds]], which controls capacity through weight norms rather than parameter counts; the covering-number viewpoint is developed in [[Covering numbers and metric entropy]], and the alternative Rademacher route is described under [[Rademacher complexity]]. They also complement the representational side of the subject in [[Expressivity of transformers]]: a class can represent functions with few samples when its norm-bounded weights make interactions sparse, while its worst-case capacity over all sequences is controlled logarithmically or not at all by the sequence length ([[edelman2022inductive]], Section 5; [[trauger2023sequence]], Section 1). The distinction between capacity on a fixed length and behavior on longer inputs is the subject of [[Generalization to longer sequences]], and the gap between test and training risk is the [[Generalization gap (definition)]] that the uniform bound controls.
