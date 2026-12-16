---
type: result
summary: "On a multiple-choice binding task with tulu-13b, copying the activations of an option's suffix switches the bound label, which the paper reads as direct binding rather than binding IDs."
rigor: empirical
provenance: published
source: "[[feng2024binding]]"
locator: "Appendix E, Direct binding in MCQ and Experiments"
shows: ["[[Direct binding]]"]
excludes: ["[[Binding ID mechanism]]"]
about: ["[[Entity binding]]"]
assumes: ["[[Multiple-choice binding task]]", "[[Autoregressive next-token objective]]"]
unreported: [initialization, algorithm, regime]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

On a [[Multiple-choice binding task]] built from SST-2 with the options written before the review, LLaMA-30b does not solve the reversed format, while the instruction-tuned tulu-13b does. [[feng2024binding]] copy suffixes of each option line's activations from a source context into a target context and measure the change in belief. Copying the activations of the tokens for "ative" and the following whitespace, which have the same surface form in the two contexts, is enough to almost completely change the belief: those activations carry both the option text and its label. The paper concludes that the binding is [[Direct binding|direct]] at those activations rather than through binding IDs, since under a [[Binding ID mechanism]] the option activations should contain only the option text and a binding ID that is identical in the two contexts.

```quote
While binding IDs are used for many tasks, they are not universal. [...] Interestingly, copying over the activations for the tokens corresponding to “ative” and the whitespace following it suffices for almost completely changing the belief, despite having a surface token form that is identical at those two tokens (“ative $\langle$WS$\rangle$ ” for both source and target contexts). This suggests that those activations captures the binding information that contains both the label and the option text. This leads to the conclusion that binding information is bound directly at those activations, instead of indirectly via binding IDs. In contrast, binding ID would have predicted that substituting these two tokens would not have made a difference, because the option activations $Z_{O}$ should contain only information about the option text and the binding ID, which is identical for our choice of source and target contexts.
```

## Method

The source takes a target context assigning one label to "Negative" and another to "Positive", and a source context with the assignments reversed, and copies increasingly short suffixes of the option lines' activations from source into target, plotting the accuracy of the changed belief against the copied portion. It uses tulu-13b, one of the models that solves the option-first task. The MCQ prompt template puts the labeled options before the review, so that the label-option binding must be represented before the review is read.

## Remarks

The result is a single experiment on one instruction-tuned model, tulu-13b, and the paper presents direct binding as an alternate mechanism it does not characterize in general. It does not rule out a binding ID mechanism in other multiple-choice tasks or models.
