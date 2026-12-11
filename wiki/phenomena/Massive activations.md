---
type: phenomenon
summary: A few hidden-state activations of trained language models are thousands of times larger than the median, sit in fixed feature dimensions, and act as input-independent biases.
home: "[[Phenomena]]"
prerequisites: ["[[Transformers]]", "[[Residual stream]]"]
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> In every pretrained language model examined, a handful of hidden-state activations are thousands of times larger than the median of their hidden state, they sit in fixed feature dimensions, and they act as input-independent biases.

**Massive activations** are single entries of a hidden state that are orders of magnitude larger than the rest, of which a model has only a handful among tens of millions. Mingjie Sun, Xinlei Chen, J. Zico Kolter and Zhuang Liu reported them in 2024, in the hidden states of pretrained language models of many families, and showed that they behave as constants that the model depends on [[sun2024massive]]. They matter for two reasons. A few scalars among tens of millions of activations decide whether a model can generate text at all, and both papers connect the phenomenon to the quantization of language models (Section 7 of [[sun2024massive]] and Section 4 of [[yu2024super]]). And they show that the residual stream of a trained transformer carries constants as well as content: the paper's reading is that a bias term, which a linear layer would have as a parameter, is instead written into the activations of a few token positions.

## The phenomenon

The definition is a criterion on one hidden state: an activation is massive if its magnitude surpasses 100 and is at least or around 1,000 times the median magnitude of that hidden state ([[Massive activation]]). The criterion is loose by design, and it identifies the same few entries across models of very different sizes (Section 2 of [[sun2024massive]]).

![[Massive activations occur in pretrained transformer language models]]

The finding is not confined to one model family. The paper reports it in LLaMA 2, LLaMA 3, Mistral, Mixtral, Phi, MPT, Falcon, the OPT models and the GPT-2 models, from GPT-2 itself to LLaMA2-70B, and in the instruction-tuned LLaMA2 and Mistral models of Appendix A.2, where the values and positions change little, except that Mixtral-8x7B loses its newline-token activations (Appendix A of [[sun2024massive]]). The feature dimensions are fixed for a model: two in LLaMA2-7B, at positions 1415 and 2533, and two in LLaMA2-13B, at 2100 and 4743 (Section 2.2 of [[sun2024massive]]). The token positions are fewer and depend on the model: the paper groups the language models into three kinds by where the activations sit, and all three include the starting token; one adds only that, one adds the first period or newline, and one adds delimiter tokens and low-semantics words such as "and" or "of" (Section 2.2 of [[sun2024massive]]).

The profile across depth is the same in every model examined, and it is abrupt rather than gradual (Section 2.1 of [[sun2024massive]]).

![[Massive activations stay constant through the middle layers]]

The activation appears after one layer of computation, holds a nearly constant value through most of the middle of the model, and falls away near the end. The paper takes the abruptness of its first appearance as evidence that it is not the result of gradual accumulation through many layers but of a mechanism that acts in one place (Section 2.1 of [[sun2024massive]]).

The clearest evidence that the values are biases and not content is an intervention. The paper sets the massive activations of a hidden state to chosen values, feeds the altered state to the next layer, and measures what the model does (Section 3 of [[sun2024massive]]).

![[Massive activations act as input-independent biases]]

Setting them to zero destroys the model, while setting each to its mean, computed over 100 sequences, leaves perplexity and zero-shot accuracy nearly unchanged. The paper reads this as the values being constants that do not depend on the input. An equal number of activations of median magnitude, set to zero in the same way, causes no drop in performance (Section 3 of [[sun2024massive]]).

## The smallest model that shows it

The smallest model in which the paper examines the phenomenon is GPT-2: 12 layers, 768 features and 12 heads per layer (Table 7 of [[sun2024massive]]). It has massive activations, and it is small enough that the authors train three versions of it from scratch to test what the activations are for: the standard model, a model with a learnable sink token prepended to each sequence, and a model with an explicit bias in attention.

![[Explicit attention biases remove massive activations]]

The model with the explicit bias has no massive activations, at the same validation perplexity as the other two. In that model each attention head has a learnable key vector and a learnable value vector concatenated with its keys and values, so that every query can put weight on a key that belongs to no token and receive a value that belongs to no token. That is the function the paper attributes to the massive activations, and the model no longer has to write it into the activations of a token (Section 4.3 of [[sun2024massive]]).

The mechanism of the bias is visible in the arithmetic of one layer. A hidden state $h^{(l)}$ is the sum of the previous state and the output of the attention and MLP blocks. In the attention block the state is normalized before the query, key and value projections. When a few entries of the state are huge, the normalization divides by a quantity that those entries dominate, so the normalized vector is close to a sparse vector with a large value in those few coordinates and almost nothing elsewhere. The projections then give key and value states for those tokens that are nearly the same across the tokens of one input, and the value updates they contribute are nearly the same across different inputs, so that attention that puts its weight there adds the same vector to every position it writes to. The paper states this account in Appendix B.2 of [[sun2024massive]], and the next section gives the measurement of what creates the huge entries in the first place.

## Explanations

The super weight paper says that the earlier paper explained the activations as bias terms but did not explain how they are created or why they are always in the same positions (Section 3.1 of [[yu2024super]]). Its account of their creation is a single weight. The super weight paper finds that the massive activation of a language model is produced by one scalar entry of the down-projection matrix of an early MLP layer, which multiplies a large input activation into an even larger output one [[yu2024super]]. The weight is not the largest of the outlier weights, and there are at most six of them in each model.

![[The super weight creates the massive activation]]

Removing the weight reduces the activation's magnitude by 75%, and restoring the activation after removing the weight recovers only about 42% of the lost accuracy, so the weight acts partly through the activation and partly otherwise (Section 3.2 of [[yu2024super]]). Besides creating the activation, the weight suppresses the likelihood of stopwords: removing it multiplies the probability of "the" by about 2, of "." by 5 and of "," by 10 in Llama-7B, so that stopwords come to dominate the top of the output distribution (Section 3.2 of [[yu2024super]]).

The account of what the activation is for is the earlier paper's: it gives attention a bias term. The paper shows that attention is concentrated on the tokens that carry the activations, and that the value updates from those tokens are nearly identical across queries, so that they add a constant vector to the attention output (Section 4.2 of [[sun2024massive]]).

![[Massive activations concentrate attention on their tokens]]

The paper reads the GPT-2 experiment above as evidence that this is the function and not a side effect: a model that has an explicit attention bias does not develop massive activations. The paper also reports the same concentration in DINOv2-reg ViT-G, where the [CLS] token's attention goes to register 3, which carries the activations (Section 5 of [[sun2024massive]]).

The paper connects its finding to [[attention sinks]], the observation that models attend heavily to the first token of the sequence. Its measurements agree with that observation in the models whose massive activations are confined to the starting token, and go beyond it in the models that also have them at delimiter or word tokens, where the attention goes to those tokens as well (Section 4.1 of [[sun2024massive]]).

## How robust is it?

The phenomenon is reported in more than twenty released checkpoints across nine model families, from GPT-2 to LLaMA2-70B, and it survives instruction fine-tuning: the values and positions of the activations in LLaMA2-7B-Chat and LLaMA2-13B-Chat are largely those of the pretrained models (Appendix A.2 of [[sun2024massive]]). The one exception the paper reports is Mixtral-8x7B, whose activations leave the newline token after fine-tuning.

It also occurs outside language models, but not in all of them. Two vision transformers of the same size have it and a third does not (Section 5 of [[sun2024massive]]).

![[Massive activations occur in CLIP and DINOv2 vision transformers]]

![[MAE vision transformers show no massive activations]]

The contrast matters for how the phenomenon should be stated: the paper finds it in CLIP and DINOv2 but not in MAE, a transformer of the same size. In the vision transformers where it occurs, the token positions vary with the image, unlike the fixed positions of the language models, and the activations appear late in the model rather than early (Section 5 of [[sun2024massive]]).

Two limits of the evidence are worth keeping in view. The paper's measurements over a corpus use 100 sequences of 4,096 tokens from RedPajama, and its statements about the input-independence of the values rest on the variation across those sequences. And the experiment that removes the need for the activations is run on GPT-2 only; the paper says its experiments were limited to a small GPT-2 model for computational reasons (Section 7 of [[sun2024massive]]).

## What is not understood

Nothing in [[sun2024massive]] or [[yu2024super]] predicts the phenomenon from the training setup. The papers report where the activations are, what creates them and what they do, not why pretraining produces them, why in these layers and tokens, or why some vision transformers have them and others do not.

- **Why a super weight forms.** [[yu2024super]] identifies the weight and shows what it does, and says nothing about what in pretraining makes one entry of a down projection grow to the size at which it dominates the output.
- **Whether the bias has to be written this way.** A model with an explicit attention bias does not develop the activations and reaches the same perplexity, which suggests the function can be supplied directly (Section 4.3 of [[sun2024massive]]). Whether a model trained that way is better or worse on anything else is not measured.
- **How the phenomenon scales.** The largest models examined are LLaMA2-70B and LLaMA3-70B. Whether the number of massive activations, their magnitudes or their positions follow a pattern with size is not reported.
- **What sets the values.** Setting an activation to its mean leaves performance unchanged, and setting it to zero destroys performance (Section 3); the paper does not report other values, beyond the amplification experiment of [[yu2024super]], which finds that scaling the super weight slightly improves accuracy on some benchmarks (Section 3.2).
- **The effect of the training recipe.** Neither [[sun2024massive]] nor [[yu2024super]] varies the optimizer, the learning rate or the weight decay of the pretraining runs, so the dependence of the phenomenon on the training recipe is not known.
