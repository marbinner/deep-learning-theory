---
type: concept
summary: "How the loss of a sparse mixture-of-experts language model scales with its dense size, its number of experts and the size of each expert."
home: "[[Scale and emergence]]"
prerequisites: ["[[Neural scaling laws]]", "[[Mixture of experts layer]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A routed language model has two size axes, its dense size and its number of experts, and its loss has been fitted as a power law in both, with a gain per expert that falls as the dense model grows; a later fit that varies the number of training tokens and the size of the experts finds the sparse model ahead of the dense one at every compute budget.

**Scaling laws for mixture of experts** are the measured relations between the loss of a language model with sparsely activated experts and the sizes that can be varied in it. A dense Transformer has one size axis: the parameters, and the compute spent on a token grows with them. A [[Mixture of experts layer|routed layer]] separates the two, so that a model can hold many more parameters than the number it applies to one token, and the loss becomes a function of two sizes instead of one. The question that these laws answer is how the two trade against each other, and whether the trade survives as models grow. They extend [[Neural scaling laws]], which are the same regularities for dense models, and they matter for the same reason: a run at a small scale is meant to say what a larger one will do.

The answers are fits to large sweeps, not theorems. [[clark2022unified]] fitted the validation loss of 168 models of up to 200 billion parameters and found a law that is bilinear in the logarithms of the dense size and of the number of experts, over five orders of magnitude of size. [[krajewski2024scaling]] added the number of training tokens and the size of each expert, fitted the resulting law to more than a hundred runs, and derived from it the allocation of a compute budget that its law implies. The two disagree about what happens to the advantage of routing at a large size: the first trains every model on the same number of tokens, and the second varies it, and says that this is the difference between its conclusion and the first.

## Intuition

In a routed layer the parameters are copied $E$ times, once per expert, and a router sends each token to one of the copies. The layer's output for a token is the output of one expert, so the compute per token is that of the dense layer, while the model's parameters grow with $E$. Adding experts therefore adds capacity without adding inference cost, and the loss falls along an axis that a dense model does not have.

Two things follow. First, the sweep that measures the law must vary both sizes, because a routed model of a given dense size can be made better by more experts and a model with many experts can be made better by a larger dense part. Second, the two axes need not be worth the same. [[clark2022unified]] finds that they are not: the gain from each expert shrinks as the dense model grows, so a hundred experts are worth more on a small model than on a large one, and the law predicts a size beyond which they are worth nothing at all ([[Diminishing returns from adding experts]], [[Saturation of the benefit of routing]]).

The same fit gives a way to read the trade: level curves of constant loss through the plane of the two sizes. One point of the source's Figure 1 is that a model of 5 million dense parameters with 128 experts reaches the loss of a dense model of 55 million parameters, which needs more than ten times the compute per inference. The other direction is the warning: the gain from each expert falls as the dense model grows, so the value of an expert is a property of the size it is added to ([[Diminishing returns from adding experts]]).

The number of tokens is the third axis, and it is the one that the two studies treat differently. [[krajewski2024scaling]] states that keeping the dataset size fixed while the network grows leads to undertraining, a model that does not perform to its full potential (Section 3.2), and varies the number of tokens with the size instead: it fixes a budget, lets the parameters, the tokens and the granularity move together, and finds that the mixture of experts keeps improving relative to the dense model as the budget grows.

## The smallest model that shows it

There is no solvable model from which these laws are derived. Unlike [[Variance-limited scaling]] or [[Resolution-limited scaling with dataset size]], which are theorems about a model that can be solved, the laws on this page are fits to trained networks, and the papers say so. What plays the role of the smallest example is the smallest sweep, and in [[clark2022unified]] that is a dense model of 15 million parameters, trained with 2 to 512 experts, on 130 billion tokens. The same law that fits those runs also fits a model of 1.3 billion dense parameters, so the smallest model of the sweep shows the shape that the largest one has.

One point of the fit shows the trade in one number. The routed model that matches a dense model ten times its size at a tenth of the inference compute is a 5-million-parameter model with 128 experts; the dense model it matches has 55 million parameters. The routed model holds about 128 times its active parameters, some 640 million in all, of which 5 million are used on a token. What the example does not show is why the gain per expert should fall rather than hold: the source fits an interaction term and reads its sign, and offers no account of it.

## Formal statement

The law for a routed model at a fixed token budget is a power law in the dense size and in a saturating function of the number of experts, with an interaction between the two.

![[The loss of a routed language model is bilinear in the logarithm of its size and of its expert count]]

Solving that law for the size of the dense model that reaches the same loss puts routed and dense models on one axis, and it also locates the point beyond which routing stops paying.

![[Routed and dense language models scale alike in an effective parameter count with a cutoff]]

The second law adds the number of training tokens and the size of each expert, which the first does not vary.

![[A mixture of experts follows a power law in parameters, tokens and granularity]]

Its coefficients give an allocation of a compute budget, and the allocation is where the two studies part.

![[A compute-optimal mixture of experts keeps its advantage over a dense model as the budget grows]]

## Evidence and limits

The regularity is measured across a wide range and is fitted, not derived.

- **Range.** [[clark2022unified]] covers five orders of magnitude of size, six dense sizes and nine expert counts, and its fit is checked by leaving each model out in turn: the error in the logarithm of the loss is between $0.0056$ and $0.0058$ for the bilinear law, against $0.008$ to $0.009$ for a law without the interaction. [[krajewski2024scaling]] covers more than a hundred runs from 129 million to 3.7 billion parameters, 16 to 130 billion tokens and granularities 1 to 16, with a root-mean-square error of $0.015$ on the loss.
- **The earlier measurement.** [[fedus2021switch]] reported the trend before either fit: at a fixed number of FLOPs per token, doubling the number of experts from 2 up to 256 keeps improving the loss (Section 3.1, Figure 4), a 64-expert Switch-Base model reaches the quality the T5-Base dense baseline reaches at step 450,000 in 60,000 steps, and arbitrarily increasing the number of experts is subject to diminishing returns (Section 5).
- **Two different losses.** The first law is fitted to a held-out loss, the second to the smoothed training loss; the source of the second law follows the dense scaling-law study it cites in using the smoothed loss, and assumes the infinite-data regime. A fit to a training loss and a fit to a test loss need not have the same coefficients, and the two papers do not measure the same quantity.
- **Where they disagree.** The cutoff of [[clark2022unified]], 937 billion dense parameters for its best routing technique, is a statement about a sweep in which every model saw 130 billion tokens. [[krajewski2024scaling]] says that for a fixed training time and a growing model both families become undertrained, that the dense model wins there, and that this is why the earlier study found a cutoff; when the number of tokens is chosen with the size, it finds the sparse model ahead at every budget it reports. The two runs are in different training regimes: the first at one token count, the second at a token count chosen with the size.
- **Downstream tasks.** [[clark2022unified]] fits its law separately to each of five zero-shot tasks and finds that the coefficients differ, so the effective parameter count of one model differs by task: for a model of 110 million dense parameters with 32 experts it is 370 million on the validation set, 284 million on LAMBADA and 535 million on the Pile (Appendix E). A law for the validation loss does not fix the gain on a task.
- **Extrapolation.** The largest budget that [[krajewski2024scaling]] reports is $5 \times 10^{25}$ FLOPs, orders of magnitude beyond the runs that its fit rests on, and its optimum relies on a model of the FLOP cost of routing whose two constants are assumed rather than measured, one taken from the dense study it follows and one chosen within the range that the implementation of routing may give. [[clark2022unified]] says that the exact prediction of its cutoff depends on the precise value of the coefficient $b$ on the number of experts — the slope of a line in log-log space — and that an error of $0.01$ in it moves the predicted cutoff by an order of magnitude.
- **What is not explained.** Neither paper derives its exponents, and neither says why the return on experts should fall with the dense size. The laws give the shape of the loss surface, not its cause.

## Relation to other ideas

The dense regularities that these laws extend are [[Neural scaling laws]], and the attempts to derive exponents rather than fit them are [[Theory of neural scaling laws]], which treats models whose parameters are all used on every token and so does not cover a routed model. The trade between parameters and tokens at a fixed budget is [[Compute-optimal allocation of the training budget]] for dense models, and [[A compute-optimal mixture of experts keeps its advantage over a dense model as the budget grows]] is the same calculation with the number of experts as a third variable.

On the architecture side, the [[Mixture of experts layer]] is the object whose sizes these laws vary, and the routing rule is a condition of its own: [[Switch routing]] sends each token to one expert with an auxiliary balancing loss, [[Expert choice routing]] lets each expert choose its tokens, and the two papers on this page use different rules. The granularity of [[krajewski2024scaling]] is related to the fine-grained expert segmentation of [[DeepSeekMoE]]: the source says that Dai et al. segment experts into smaller ones and add [[Shared experts|shared experts]], and that this approach and the one of Liu et al. can be interpreted as modifying granularity. The question of what a sparse model can represent that a dense one of the same compute cannot is [[Expressivity of mixture of experts]].

Two things are open. The first is whether the advantage of routing holds at the largest sizes: the fits disagree, and [[krajewski2024scaling]] attributes the difference to how long the models are trained, which is itself the subject of [[Data-constrained scaling laws]] and [[Scaling of hyperparameters]]. The second is why the exponents have the values they do, which is open for dense models as well.
