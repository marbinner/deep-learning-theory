---
type: concept
summary: "A direction in activation space that carries a task demonstrated in the context and triggers the task when added elsewhere."
home: "[[Interpretability]]"
prerequisites: ["[[Residual stream]]", "[[In-context learning]]", "[[Activation patching]]"]
frameworks: []
models: []
architectures: ["[[Transformers]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> In several autoregressive transformer language models, a task demonstrated by examples in a prompt is carried by a vector in the residual stream assembled from a few attention heads' task-conditioned mean outputs, or from the hidden state of an arrow token at an intermediate layer. Adding or patching that vector into a prompt without examples triggers the task, though the effect is strongest in early-middle layers and falls to near zero in late layers, the vector's decoded output vocabulary is not enough to reconstruct its effect, and some tasks resist vector composition.

**Function vectors** are vectors in a transformer's activation space that carry a task demonstrated in context and trigger it when added to the model's forward pass. [[todd2024function|Todd et al. 2024]] extract one for a task as the sum of the task-conditioned mean outputs of a small set of attention heads selected by causal mediation, and call it a function vector; [[hendel2023incontext|Hendel et al. 2023]] extract a related task vector as the hidden state of an arrow token at an intermediate layer, computed with a dummy query and patched back into a forward pass on the query alone. Both are empirical studies of pretrained language models from 2.8B to 70B parameters, and they sit at the meeting of [[In-context learning]] and mechanistic interpretability: a behaviour produced by a prompt is localized to a direction that can be extracted, added, and moved to another context. They are not the weight-space [[Task vector|task vectors]] of [[ilharco2023editing|Ilharco et al. 2023]]; both encode a task, and weight-space task vectors support negation and addition while function vectors compose by vector arithmetic on some tasks and resist composition on others.

## Intuition

A language model given a few input-output pairs in its prompt performs the demonstrated task on a new query without changing any parameter. One way to look for what carries the task is to hold the model's input fixed and intervene on its hidden states: take a prompt whose labels are shuffled so the model cannot infer the task, and replace an attention head's activation on it by the head's mean activation over clean prompts for the task. [[todd2024function]] do this for attention heads and measure the change in probability of the correct answer, the [[Indirect effect of a mediator|indirect effect]] of the head. A small set of heads has a large effect across many tasks; their task-conditioned mean outputs can be summed into one vector, the [[Function vector|function vector]]. Because each head writes its output into the [[Residual stream]] by addition, the sum lies in the same space as the residual stream and can be added back to a hidden state at another layer.

The premise is that the task is represented as a direction in that stream: if a prompt's demonstrations cause some heads to write a task-specific vector, then adding that vector to a different prompt should make the model run the demonstrated task there. [[hendel2023incontext]] test a related form of the same premise by taking the hidden state of the arrow token after the demonstrations as a task vector, and using it to modulate a forward pass that sees the query but none of the demonstrations. [[todd2024function|Todd et al.]] call their vector a function vector because their paper presents evidence that it triggers a computation of the function rather than only shifting word probabilities: its effect falls to near zero when added in late layers, and a vector reconstructed to have the same output vocabulary does less well.

## The smallest model that shows it

The papers do not build a solvable toy model of the mechanism; the smallest model in which [[todd2024function]] measure it is GPT-J 6B, a 28-layer decoder-only transformer with 16 attention heads per layer. There a task is represented by at most ten attention heads, whose task-conditioned mean outputs are summed into a function vector and added at layer 9, about one third of the depth. The task is demonstrated by ten-shot prompts in the paper's default question-answer template, and the vector is evaluated on a shuffled-label prompt, in which each demonstration's answer is replaced by a random one, and on a zero-shot prompt that contains only the query.

For an antonym task in GPT-J, averaging the outputs of the selected heads over prompts, summing them, and adding the sum to a zero-shot prompt is enough for the model to produce antonyms on inputs it would otherwise answer without the task. The same construction is applied to capitalize, country-capital, English-French, present-past and singular-plural tasks, and the paper compares the sum of the selected heads to the simpler average of the hidden state over the same prompts; the selected-head sum does better in both the shuffled-label and zero-shot settings. [[hendel2023incontext]] use the smallest model of their set, Pythia 2.8B, together with GPT-J 6B and larger models, on 18 single-token-output tasks, and select the layer at which the task vector is read on a development set for each model.

## Formal statement

The two definitions of [[todd2024function]] and [[hendel2023incontext]] apply to prompts of a fixed form.

![[Function vector]]

![[In-context task vector]]

![[In-context prompts for a task]]

Both interventions add or replace a vector in the residual stream at a chosen layer without changing any weight. In the definition of [[todd2024function]], the vector is the sum over a selected set of attention heads of their means over the task's prompts, evaluated at the last token position, and it is added to the hidden state at any layer; the paper selects the heads by average indirect effect over a set of tasks. In the definition of [[hendel2023incontext]], the vector is one hidden state of the arrow token, extracted with a dummy query so that it is independent of the query, and patched into the same layer of a forward pass that contains only the query and the arrow token. The rest of this page reports what the papers measured with these interventions.

## Evidence and limits

The evidence is empirical and comes from measuring task accuracy on the extracted vectors in the models and tasks each paper studied. [[todd2024function]] extract the vectors by causal mediation on attention heads; [[hendel2023incontext]] extract them as arrow-token hidden states and compare a patched forward pass with ordinary in-context learning.

### Recovering the task in other contexts

![[Adding a function vector recovers the demonstrated task in zero-shot and shuffled-label prompts]]

![[Function vectors transfer to new prompt templates and natural text]]

The first result is on six representative tasks in GPT-J, GPT-NeoX and Llama 2 70B, and on 34 additional tasks in GPT-J and Llama 2 70B; the second changes the prompt's form and uses natural-language templates in GPT-J. In both, accuracy is measured on test queries the model answers correctly from a ten-shot prompt, and the paper reports that including incorrect in-context answers changes the result only slightly (Appendix D of [[todd2024function]]). The in-context and template evaluations are top-1 accuracy on the first token of the answer; the natural-text evaluations count a success when the correct answer appears within 5 generated tokens (10 for country-capital), checked by a regular expression.

### Where in the network the vector acts

![[Function vector effects peak in early-middle layers and fall to near zero in late layers]]

This layer profile is one of the paper's three arguments that the vector triggers a nonlinear computation rather than acting as a direct word-embedding offset; the other two are the reconstruction and cyclic-task experiments below (Appendix A of [[todd2024function]]). It is an observation about where adding the vector changes the output, not an identification of the components that read it.

### What the vector contains and how it composes

![[A function vector's decoded vocabulary does not reconstruct its effect]]

![[Function vectors compose by vector arithmetic for some tasks]]

The first shows that matching the vector's decoded output distribution does not recover its accuracy, even when all 50k vocabulary tokens are matched. The second shows that some list tasks can be built by adding and subtracting vectors and others cannot; the paper offers the separation of word selection from word transformation as a hypothesis for why (Section 3.3 of [[todd2024function]]).

### Attention heads and induction heads

![[Some attention heads carrying a function vector are induction heads and others are not]]

The selected heads attend most strongly to the output tokens of in-context examples, and the paper compares them with the [[Induction head|induction heads]] of [[olsson2022induction]]: three of the ten heads with highest average indirect effect in GPT-J have high prefix-matching scores, and other high-effect heads do not. The paper suggests that induction heads play a role in the formation of function vectors, while other heads also contribute.

### A single task vector for in-context learning

![[A single in-context task vector carries most of in-context learning accuracy]]

The procedure of [[hendel2023incontext]] separates the forward pass into a part that computes a query-independent task vector from the demonstrations and a part that applies it to the query. It keeps about 80–90% of ordinary in-context learning accuracy across seven models and 18 tasks, while the baseline without demonstrations reaches 10–20%; the paper calls this a good empirical approximation, not an exact description of the ordinary pass. Its tasks have single-token outputs, and the paper says more complex in-context learning may require a more elaborate parameterization than a single task vector (Limitations of [[hendel2023incontext]]).

### Function vectors and word offsets

![[A function vector triggers a cyclic task that a constant embedding offset cannot]]

The paper uses cyclic tasks to argue that the action of a function vector differs from a constant offset of word embeddings, and also reports that its effect is near zero at late layers and is not reproduced by a vector fitted to the decoded vocabulary (Appendix A of [[todd2024function]]). The argument excludes a constant vector offset of word embeddings for a cyclic task; the paper presents it alongside its experiments on function vectors.

### Limits

The results are observations on the models and tasks each paper measured, mainly GPT-J, GPT-NeoX, Llama 2 and Pythia on short curated tasks. Neither paper reports how the models were initialized, and neither gives pretraining details beyond the model names, sizes and training-token counts it cites; the papers do not give a mechanistic account of how a function vector is formed by the heads that carry it or how later layers use it: [[todd2024function]] say function vectors are not yet a complete account of in-context learning, and [[hendel2023incontext]] say they do not explain how the transformer forms or applies the task vector. The composition result succeeds on some list tasks and fails on others, and the vector's causal effect is measured mostly by top-1 accuracy, which the paper notes can understate its promotion of plausible answers in the query-specific vocabulary (Appendix N of [[todd2024function]]). [[todd2024function|Todd et al.]] extract their vectors from prompts and tasks the model already performs correctly in context; [[hendel2023incontext|Hendel et al.]] do not filter their tasks this way.

## Relation to other ideas

Function vectors are a causal, activation-space counterpart to the weight-space [[Task vector|task vector]] of [[ilharco2023editing|Ilharco et al. 2023]], which is the difference between fine-tuned and pretrained weights and supports [[Task arithmetic and model merging|negation and addition]] of tasks; [[hendel2023incontext]] note that they borrow the name for their activation-space vector. They also belong with [[Steering vectors]]: [[Activation addition]] builds a direction from a pair of contrast prompts and adds it to change a behaviour, whereas a function vector is built from task-conditioned attention-head outputs selected by causal mediation and is evaluated on executing the demonstrated task. Compared with a [[Steering vectors|steering vector]] built from contrast pairs, the function vector is extracted from the same in-context prompts whose task it triggers, and its paper tests transfer across prompt templates and natural text.

Methodologically, the extraction of [[todd2024function]] is an application of [[Activation patching]] and of the [[Indirect effect of a mediator|indirect effect]]: the mean task-conditioned output of a head is substituted into a prompt with shuffled labels to score the head's causal role. The paper's comparison of a function vector with its decoded vocabulary relates to the [[Logit lens|logit lens]] and the view that intermediate states can be read through the unembedding, and its finding that the decoded vocabulary is insufficient is evidence that the vector carries more than a distribution over output words. The relation to [[Induction heads|induction heads]] is partial: in GPT-J, three of the top ten heads by average indirect effect have high prefix-matching scores, and the paper says other heads contribute relevant information that may not be induction heads of that kind.
