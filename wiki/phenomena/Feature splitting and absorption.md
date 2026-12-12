---
type: phenomenon
summary: "A wider sparse autoencoder dictionary splits a feature into finer ones, and a general feature can be absorbed into more specific latents that fire in its place."
home: "[[Interpretability]]"
prerequisites: ["[[Superposition]]"]
frameworks: []
models: []
architectures: ["[[Transformers]]"]
status: partial
review: draft
---

> [!claim]
> As the dictionary of a sparse autoencoder grows, a feature that one latent tracked can be tracked by several finer latents, and when the features form a hierarchy the general latent can stop firing on some of its cases while a more specific latent fires there and carries its direction.

A [[Sparse autoencoder (definition)|sparse autoencoder]] is trained to reconstruct a model's activations from a sparse combination of a much larger number of directions, on the hypothesis that the activations are a sparse combination of more features than the layer has dimensions, which is [[Superposition]]. **Feature splitting** is the observation that a wider dictionary represents a feature with several more specific latents where a narrower one represents it with one. **Feature absorption** is the failure that [[chanin2024absorption]] identifies in the same dictionaries: a latent that appears to track an interpretable feature stops firing on some of the cases in which the feature is present, and a more specific latent fires in its place with a component of the feature's direction.

The distinction matters because a latent's most active examples can be misleading ([[chanin2024absorption]], Section 6). A split feature is still interpretable in its parts, and the paper says that which of two dictionaries is more useful depends on what the reader wants; an absorbed latent instead has arbitrary false negatives in its mainline interpretation ([[chanin2024absorption]], Section 5.3 and the Conclusion). The paper reports both in the Gemma Scope dictionaries of Gemma-2-2B, measures absorption in hundreds of dictionaries, and proves that the sparsity penalty favours it in a two-feature model.

## The phenomenon

The paper finds feature splitting in the Gemma Scope dictionaries and gives one pair of latents as an example: in a 16k-wide dictionary of layer 0, one latent tracks tokens that begin with a lowercase "l" and another tracks tokens that begin with an uppercase "L", where the definition of splitting says that a narrower dictionary tracks the feature with one latent ([[chanin2024absorption]], Section 5.3).

![[Feature splitting in a wider Gemma Scope dictionary]]

The failure appears in the same dictionaries. The latent that the paper identifies as the main "starts with S" latent classifies the first letter with an F1 of 0.81 and fires on most tokens that start with S, but it does not fire on the token `_short`. A latent that fires on variants of "short" fires there instead, carries a small component of the "starts with S" direction, and has the largest effect on the model's answer when it is ablated ([[chanin2024absorption]], Section 5.2).

![[Feature absorption in a Gemma Scope latent for the first letter S]]

The paper turns this case study into a measurement, and applies it to the Gemma Scope dictionaries of width 16k and 65k at layers 0 to 17. The mean rate rises with the width of the dictionary and with its sparsity, and absorption appears in the dictionaries the authors train themselves on two other language models ([[chanin2024absorption]], Section 5.3).

![[Feature absorption rate rises with dictionary width and sparsity]]

## The smallest model that shows it

The smallest trained toy model in which the paper shows absorption has four features, each a unit vector, any two orthogonal, and four latents, so that a dictionary with one latent per feature exists. One feature is made a child of another: it fires only when its parent fires. With the features firing independently the autoencoder recovers each of them with one latent; with the hierarchy it learns the absorbing solution instead, in which the parent's latent does not fire on the child's cases and the child's latent carries the parent's direction ([[chanin2024absorption]], Section 3).

![[A sparse autoencoder absorbs a hierarchical feature in a toy model]]

The paper proves that, along a one-parameter family of encoder and decoder directions that interpolates between no absorption and full absorption, reconstruction stays exact while the sparsity loss falls linearly in the degree of absorption. The total loss therefore falls with absorption whenever the child fires together with the parent with positive probability ([[chanin2024absorption]], Appendix A.2).

![[Absorption lowers the sparse autoencoder loss for hierarchical features]]

What the toy model does not show is that the learned weights are exactly the one-parameter family of Appendix A.2, or that the features of a language model are of this kind. The proof is about the loss along that family, and the paper says that an optimization process will favour increasing absorption assuming the autoencoder learns or is constrained to those forms. The toy features are orthogonal and their activations are exact sums ([[chanin2024absorption]], Section 3 and Appendix A.2), whereas the premise the paper adopts for a language model is that its feature directions overlap slightly, which is superposition ([[chanin2024absorption]], Section 1).

## Explanations

The paper's explanation is the sparsity penalty. When a dense feature always co-occurs with a sparser one, a dictionary can represent the sparse feature's latent as carrying both directions and stop firing the dense feature's latent on those cases. That fires one latent instead of two, reconstructs the same activation, and lowers the sparsity loss, which is what the proposition in the previous section shows for the two-feature family ([[chanin2024absorption]], Appendix A.2).

The same mechanism is offered for dictionaries without an $\ell_1$ penalty. In a batch TopK dictionary, where sparsity is a fixed number of active latents and there is no penalty term, the paper reports the same pattern and says that absorption increases sparsity, which allows better reconstruction at a given number of active latents ([[chanin2024absorption]], Appendix A.3).

The paper attributes absorption to the sparsity penalty together with the hierarchy of the features, and it demonstrates the second in its toy model by comparing independent features, which it recovers, with a hierarchy, which it absorbs ([[chanin2024absorption]], Section 3). It does not discuss a different explanation.

## How robust is it?

The paper's abstract says its investigation suggests that varying SAE sizes or sparsity is insufficient to solve the issue ([[chanin2024absorption]], abstract). The rate is higher for wider and for sparser dictionaries, so neither direction of that trade-off removes it, and the paper reports absorption in dictionaries it trains itself, with an $\ell_1$ penalty on Qwen2 0.5B and [[Llama 3.2 1B]] and with a TopK constraint on Llama 3.2 1B (Section 5.3).

The phenomenon is graded rather than all or nothing. With variance in the firing magnitudes of the parent and the child, the paper reports partial absorption, in which the parent's latent still fires when both features are active but weakly, and stops firing altogether when the magnitude of the parent falls below a threshold. With imperfect co-occurrence, in which the child fires without the parent five per cent of the time, the paper reports a weaker version of the same pattern ([[chanin2024absorption]], Appendix A.3).

The measurement is deliberately conservative. It counts a token as absorbed only when one latent has the most negative ablation effect, has a cosine similarity with the LR probe above 0.025, leads the next latent by at least 1.0, and the feature's own latents do not fire at all, so it misses several latents that absorb together and features whose latents fire weakly, and the paper calls it an under-estimate of the true rate. It also cannot be applied past layer 17 of Gemma-2-2B, because the ablation on the subject token stops changing the model's answer once attention has moved the first-letter information to the prediction token ([[chanin2024absorption]], Section 5.3 and Appendix A.12).

## What is not understood

The paper's explanation is qualitative: a dense feature that co-occurs with a sparser one can be absorbed into the sparser feature's latent. It gives no quantitative predictor, from the statistics of a feature or from the training of the dictionary, of which features will absorb, and its measurement finds the absorbing latent of a feature only after the dictionary is trained ([[chanin2024absorption]], Section 5.3 and the Conclusion).

Whether absorption matters for the uses of a dictionary is not measured on a downstream task. The paper says that it suggests latents may be unreliable classifiers and that techniques which seek to describe circuits in terms of a sparse combination of latents will be more difficult, and it reports no experiment on a downstream circuit or classifier that measures the cost ([[chanin2024absorption]], Section 1 and the Conclusion).

The paper's proposals for a remedy are directions for future work, not results. It names Meta-SAEs, attribution dictionary learning and structured sparsity such as the group lasso or hierarchical sparse coding as approaches that may solve or mitigate absorption, and says it is hopeful about the first, without reporting an experiment that removes absorption ([[chanin2024absorption]], Section 7).

Finally, the paper's measurement stops where its causal intervention stops, at layer 17 of Gemma-2-2B, and it says that absorption probably occurs at later layers but is not measured there. The paper does not measure the rate at those layers, or in models larger than the ones it studies ([[chanin2024absorption]], Appendix A.12).
