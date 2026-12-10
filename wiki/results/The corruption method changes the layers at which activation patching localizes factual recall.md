---
type: result
summary: On factual recall in GPT-2 XL, Gaussian noising of the subject token gives a clear peak at early-middle MLP layers that symmetric token replacement does not, and across window sizes the peak under noising is 2 to 5 times higher.
rigor: empirical
provenance: published
source: "[[zhang2024best]]"
locator: "Section 3.1, Results on corruption methods"
assumes: ["[[Factual recall task]]", "[[Causal language modeling on natural text]]"]
unreported: [initialization, algorithm]
quantity: ["[[Indirect effect of a mediator]]"]
about: ["[[Activation patching]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On [[factual recall task|factual recall]] prompts in GPT-2 XL, patching the MLP activations at the last subject token localizes the effect differently under the two corruption methods. When the subject token is corrupted by Gaussian noising, the patching effect has a clear peak at early-middle layers, around layer 16. When it is corrupted by symmetric token replacement, that peak is not salient at all, with either of the two metrics the paper uses. Across window sizes, the peak under Gaussian noising is 2 to 5 times the peak under replacement. The paper says that this does not show that the results under Gaussian noising are illusory: on some arithmetic tasks in GPT-J, replacement gives the sharper concentration.

```quote
For patching MLPs in the factual association setting, Meng et al. (2022) show that the effects concentrate at early-middle layers, where they apply GN as the corruption method. Our main finding is that the picture can be largely different by switching the corruption method, regardless of the choice of metric. [...] This is a robust phenomenon: across window sizes, we find the peak value of GN to be 2×–5× higher than STR; see Appendix G.1 for further plots on GPT-2 XL in this setting.
```

## Method

The experiment patches the MLP activations at the last subject token of 145 pairs of factual prompts, drawn from the dataset of [[meng2022locating]] and paired so that the two prompts of a pair are semantically similar. The corruption methods are Gaussian noising, which adds noise with a standard deviation three times that of the token embeddings to the embedding of the subject token, and symmetric token replacement, which replaces the subject of one prompt by the subject of the other. At each layer the source restores a window of five adjacent MLP layers at once, and it repeats the experiment for windows of three and ten layers. The effect is measured by the probability of the correct object and by its logit difference from the object of the paired prompt, and is averaged over the pairs.

## Remarks

The paper does not claim that Gaussian noising is wrong and replacement right: it says that the two can lead to inconsistent localization, and that noising may put the model off the distribution of its training inputs. The finding is about the shape of the localization plot, not about the total effect of corruption. The models are GPT-2 XL (1.5 billion parameters) and, in the appendix, GPT-2 large and GPT-J.
