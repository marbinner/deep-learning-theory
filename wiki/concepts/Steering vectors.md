---
type: concept
summary: A direction in a language model's activation space that is added during a forward pass to raise or lower a behaviour, and what the methods that build it and the theory of it say.
home: "[[Interpretability]]"
prerequisites: []
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> A steering vector is a direction in a model's activation space that is added to the activations during a forward pass, without any parameter being updated, so that the output changes in the direction the vector was built for. In the language models where it has been measured, a direction computed from examples of a behaviour raises or lowers that behaviour, but the evidence covers a small number of behaviours, the strength that is useful is limited by the quality of the text, and the effect on behaviours other than the one the vector was built for is measured only by a few benchmarks.

**Steering vectors** are the intervention half of the [[linear representation hypothesis]]. If a concept is encoded as a direction in a model's activations, then reading the concept is a projection onto that direction, and changing it is the addition of a multiple of it. A steering vector is the vector that is added: it is computed from examples of the behaviour, added at a chosen layer during the forward pass, and controlled in size by a multiplier. Applying it costs one forward pass, needs no gradient and no labelled answers beyond the examples that build the vector, and it can be turned on and off per request.

The interest is twofold. As a tool, steering changes a model's behaviour without retraining it, which is why it is used on refusal, truthfulness, sentiment and toxicity. As evidence, it is read as the causal test of a linear representation ([[turner2023steering]], Section 5): a probe shows that a concept can be read from the activations, and an intervention shows that the model uses the direction. The theory is exact only for a model whose output is a softmax of an inner product, and the practice is measured on language models from 1.5 to 72 billion parameters ([[turner2023steering]]; [[panickssery2024steering]]; [[li2023inference]]; [[arditi2024refusal]]).

## Intuition

Suppose the activation vector $h$ carries a feature with strength equal to its projection onto a unit direction $u$, and suppose everything else the model computes depends on $h$ only through that projection. Then adding $\kappa u$ to $h$ raises the strength of the feature by $\kappa$, and changes nothing else. This is the picture that makes a steering vector work, and it is also the reason a steering vector need not work: a real network computes many things from $h$, and a direction that is not exactly the feature's direction moves all of them a little.

The construction of the vector follows from a contrast. If two prompts differ only in the property to be steered—"Love" and "Hate", or a factual and a hallucinatory answer to the same question—then the difference of their activations is a vector that points along the property, because everything the two prompts share cancels. Averaging that difference over many pairs reduces the noise that any one pair carries ([[panickssery2024steering]], Section 2). A probe takes the other route: it fits a linear classifier to activations labelled by the property, and its normal is the direction that best separates the two classes.

In the model of the next section, the effect of adding the vector is a shift of the log-odds of the property, and the size of the shift is the multiplier times the projection of the vector onto the property's direction. That is why the multiplier is a dial: it sets how strongly the model moves, and turning it up far enough changes the feature so much that the rest of the computation degrades. Three of the methods below report this ceiling, at different strengths and in different measures ([[turner2023steering]]; [[panickssery2024steering]]; [[li2023inference]]); the fourth removes a direction from every activation, and adds it back without a multiplier ([[arditi2024refusal]]).

## The smallest model that shows it

Take the construction on [[Linear representation hypothesis]]: the [[softmax language model]] with four tokens and a two-dimensional representation space,

$$g(\text{king}) = (1, 0), \quad g(\text{queen}) = (0, 1), \quad g(\text{roi}) = (2, 1), \quad g(\text{reine}) = (1, 2),$$

and let the concept male to female have the unembedding direction $g(\text{queen}) - g(\text{king}) = (-1, 1)$, which is also the difference for the French pair. Under the Euclidean inner product, which is a [[causal inner product]] in this construction, the embedding direction is the same vector, $\bar e_c = (-1, 1)$.

For a context with embedding $e(x)$, the log-odds that the next token is the female member of a pair is $e(x)^\top (-1,1) = e_2 - e_1$. Add $\beta \bar e_c$ to the context, and the log-odds become

$$(e(x) + \beta(-1,1))^\top (-1,1) = e(x)^\top(-1,1) + 2\beta,$$

so the intervention shifts the log-odds by the same amount $2\beta$ for every context. The log-odds of the language concept are $e(x)^\top (1,1)$, and

$$(e(x) + \beta(-1,1))^\top (1,1) = e(x)^\top(1,1),$$

so they do not move, because the two directions are orthogonal. This is the smallest case of the theorem below: the probability of the target concept rises with the multiplier, and the probability of a causally separable concept does not move.

Two things in this example are specific to it. The two directions are orthogonal, which is what makes the second log-odds exactly constant rather than approximately so; [[park2023linear]] constructs a [[causal inner product]] under which causally separable concepts are orthogonal, and the Euclidean inner product need not be one. And the intervention is on the context vector, the input of the softmax. A transformer's residual stream at layer $l$ is not that vector: it is one intermediate state of a computation with attention and nonlinearities, so the calculation above does not by itself say what adding a vector at layer $l$ does.

## Formal statement

The procedure is the same in every method: a vector is added to the activations at a layer, with a coefficient, and the forward pass continues.

![[Activation steering]]

Two ways of choosing the vector come from contrast pairs. The first takes one pair of prompts and the difference of their activations.

![[Activation addition]]

The second averages that difference over a dataset of contrast pairs, and adds the result at every token position after the prompt.

![[Contrastive activation addition]]

The third chooses the vector from probes, and shifts only the attention heads whose activations predict the property.

![[Inference-time intervention]]

The fourth method removes a direction rather than adding one, to test whether a behaviour depends on it.

![[Directional ablation]]

The theory of the intervention exists for the model of the [[linear representation hypothesis]], in which the context is mapped to a vector and each token to a vector, and the probability of a token is a softmax of their inner product. In that model, adding the embedding direction of a concept changes that concept and no causally separable one ([[park2023linear]], Theorem 2.5).

![[Adding a concept direction changes that concept only]]

The theorem is about the context vector, and it says what a steering vector should be for the intervention to be exact: the embedding direction of the concept, added to the context. It does not say that a difference of intermediate activations, which is what the methods below build, is that direction, and it does not cover an intermediate layer ([[park2023linear]], Section 5). The methods below are tested, not derived.

## Evidence and limits

The clearest evidence that a steering vector changes behaviour comes from Llama 2 Chat, where vectors built by contrastive activation addition were tested on seven behaviours.

![[Contrastive activation addition changes the behaviour it steers in Llama 2 Chat]]

The score moved in the direction of the vector for all seven behaviours on multiple-choice questions, and MMLU changed little. The paper reports that the vectors also changed open-ended generations in the intended direction, with one exception in the paper's Table 4: with no finetuning, the open-ended refusal score is 4.60 under a multiplier of $-1$, 4.62 under $0$ and 4.62 under $+1$. Three limits come with the result. The behaviours are the paper's own, and they are measured by held-out questions written for them and by GPT-4's ratings. The useful multiplier is bounded: larger ones degrade the text. And the effect is not uniform across behaviours when the vector is combined with finetuning—for refusal, positive steering on top of finetuning reduced the refusal score.

The earlier, single-pair form of the method was tested on GPT-2-XL, OPT and Llama-3.

![[Activation addition steers the topic and the sentiment of a language model]]

This is the smallest demonstration of the method: one pair of prompts, one forward pass each, one vector added at one position. It also shows the cost. The injection layer and the coefficient are found by a grid search, the sentiment steering has a fluency penalty, and the paper says that the method needs access to intermediate activations, which an API does not usually give. The paper doubts that activation engineering can teach a model a new skill, and says that it has not examined the effect on reasoning (Section 5).

A probe-built vector was tested on truthfulness.

![[Inference-time intervention raises the truthfulness of an instruction-tuned LLaMA]]

This is the only result on the page built from probes rather than from contrast pairs, and the paper reports the trade-off directly: the score rises and then falls as the strength grows, because the model increasingly answers "I have no comment", and the paper presents the choice of strength as a trade-off between truthfulness and informativeness. The direction is found from labelled pairs on TruthfulQA, so the method needs such a pair set for the property. The paper says that it makes no claim about the mechanism by which the direction acts (Sections 2 and 6).

The strongest form of the claim on this page is that a single direction carries a whole behaviour. That was tested on refusal across 13 open chat models.

![[Refusal in chat models is mediated by a single direction]]

Here erasing the direction is as informative as adding it: [[directional ablation|removing its component]] from every activation prevents refusal, and adding it induces refusal on harmless instructions. The weight-space version of the removal leaves most benchmark scores within their confidence intervals, which the paper reads as the removal being specific to refusal. The paper says that the meaning of the direction is unresolved, and that its extraction is an existence proof rather than the best method.

The theory gives the direction for a concept that has an unembedding representation; the practical methods build the vector from a mean difference or a probe, without using the causal inner product. They are tested on the behaviour the vector was built for, and the measures are held-out multiple-choice questions, GPT-4 ratings, GPT-judge scores, a toxicity classifier, a sentiment classifier and a refusal-substring count. Each is a proxy, and the papers report the proxies they use.

There is a second gap between the theory and the practice. The theorem is about adding a direction to the context vector of a softmax model; the experiments add a vector to an intermediate residual stream, at one layer, and the effect depends on the layer. The paper on contrastive activation addition reports that the best layer is 13 in the 7B model and 14 or 15 in the 13B model, and that a vector from layer 13 still steers at some other layers, with a drop after layer 17 (Section 8.2). The theorem says nothing about the layer.

What the page does not have is a theory of which behaviours are steerable by one direction. The successes are on behaviours for which a contrast pair can be written—topic, sentiment, toxicity, truthfulness, refusal. The failures are reported less often: Appendix Table 7 of [[turner2023steering]] gives several notably ineffective steering vectors, and one further contrast pair was dropped before publication because its completions were unimpressive; the refusal vector of contrastive activation addition did not raise the open-ended score in that paper's Table 4. The reader should take the evidence as: in these models, for these behaviours, with these measures, a direction built this way moved the behaviour.

## Relation to other ideas

Steering is the intervention side of the [[linear representation hypothesis]]. The reading side is [[probing]]: a probe fits a direction to activations and measures how well the property can be decoded. In [[park2023linear]], the unembedding representation might be viewed as an ideal probing representation, and the causal inner product maps it to the embedding direction that steers the concept; a probe fitted to activations need not equal it.

![[A concept direction acts as a linear probe]]

[[causal inner product|The causal inner product]] is what makes a direction found in the token space usable in the context space, and it is the reason the theory can name the vector that the intervention should use.

Steering also belongs with the methods that intervene on activations rather than weights, such as [[activation patching]], which replaces an activation on one input with the same activation on another to locate the part of the computation that matters. The two differ in what they vary: patching varies the input, steering adds a fixed vector to every input. Both are read as causal evidence, and both need a measure of the behaviour that the intervention is supposed to change.

Compared with [[fine-tuning (definition)|fine-tuning]], steering changes no weight, needs no backward pass and needs no training set beyond the contrast pairs or labelled question-answer pairs that build the vector, and can be removed after generation. The papers that compare them report that steering is cheaper, and [[turner2023steering]] doubts that it can teach a skill that finetuning could; [[panickssery2024steering]] reports that steering moved the behaviour beyond finetuning for three of its seven behaviours, with a counter-example for refusal. Steering is applied at inference and ends when the intervention is removed, and neither paper measures whether its effect persists.

What is open is what the vectors mean. The direction that mediates refusal may be a direction for refusal, for harm, for danger, or for something without a name ([[arditi2024refusal]], Section 7). Whether a direction that separates activations in one layer is the direction the model uses at the next, how the effect scales with model size, and how a direction interacts with others added at the same time are questions that none of the results here settles. In the picture of [[superposition]], features are almost-orthogonal directions, so a vector for one feature carries a little of another; no result on this page measures that interference.
