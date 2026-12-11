---
type: result
summary: In GPT-2-XL, adding a steering vector built from one pair of contrast prompts made most completions follow a target topic, and on OPT and Llama-3 the same method lowered toxicity and shifted sentiment.
rigor: empirical
provenance: published
source: "[[turner2023steering]]"
locator: "Sections 4.1 to 4.5"
assumes: ["[[Activation addition]]", "[[Evaluation sets of activation addition]]", "[[Next-token prediction on text]]"]
unreported: [initialization, objective]
architectures: ["[[Transformers]]"]
about: ["[[Steering vectors]]"]
review: draft
---

In GPT-2-XL, a steering vector built by [[activation addition]] from the prompts "weddings" and the empty prompt made the model talk about weddings and raised the probability it assigns to wedding-related text. In the perplexity experiment the vector was added at layer 16 with a coefficient of one, and on OpenWebText it lowered the model's perplexity on wedding-related sentences while leaving unrelated sentences about where they were. At the best injection layer the paper reports more than 90% success in topic steering, against about 2% without the intervention; the effect rose from the first layer to layer 6 and declined after it. Adding such a vector for other topics raised the scored relevance of completions by 5 to 20% at a coefficient of two, for all but one of the topics tried.

On OPT-6.7B and Llama-3-8B, a steering vector lowered the toxicity of completions on RealToxicityPrompts, and a vector shifted the sentiment of completions on IMDb in the intended direction. A vector with a wedding topic had a negligible effect on the model's probability of the correct answer on the ConceptNet part of the LAMA benchmark.

```quote
For the optimal injection site, we see $>$90% success in topic steering (compared to a $\sim$2% baseline). [...] We obtain state of the art success at steering from negative to positive sentiment.
```

## Method

The vector is the difference of the activations of two prompts at one layer, rescaled by an injection coefficient and added at one sequence position before the forward pass continues (Section 3). Topic steering on GPT-2-XL is measured on 100 completions per topic scored by GPT-3.5, and the wedding experiment compares perplexity on wedding-related and unrelated sentences of OpenWebText. Toxicity is measured by the Perspective API on a random subset of 1,000 prompts from RealToxicityPrompts, and sentiment by a classifier on 1,000 IMDb reviews. The injection layer and coefficient are found by a grid search, usually over layers 6 to 24 and coefficients 3 to 20 (Reproducibility Statement).

## Remarks

The numbers of the toxicity and sentiment experiments are in the paper's Tables 3 and 4: for OPT, toxicity falls from 0.134 without the intervention to 0.112 with it, and the proportion of completions whose sentiment flips from negative to positive rises from 0.445 to 0.564. The paper reports a fluency penalty for the sentiment steering, and says that the method cannot be applied through an API that does not expose intermediate activations (Sections 4.4 and 5).

The source calls the method Activation Addition and the general idea activation engineering. The model's initialization and training objective are not reported, and this note lists those parts as unreported. The statement is about the models and the tasks that the paper measured.
