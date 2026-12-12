---
type: result
summary: Sorting the demonstrations so that examples of one label are adjacent lowers accuracy increasingly with the number of demonstrations, by 25.7 points at 1169-shot in-context learning on Clinic-150.
rigor: empirical
provenance: published
source: "[[bertsch2024longcontext]]"
locator: "Section 4 and Figure 5"
about: ["[[Many-shot in-context learning]]", "[[In-context learning]]"]
assumes: ["[[Tasks with input-output demonstrations]]", "[[Many-shot in-context learning (definition)]]", "[[Causal language modeling on natural text]]", "[[Initialization from a pretrained language model]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Sorting the demonstrations so that examples with the same label appear together has little effect at small numbers of demonstrations, when the average number of examples per class is low and the sorted order is close to a random one. As the number of demonstrations grows, the penalty grows: at 1169-shot in-context learning on Clinic-150, label sorting decreases accuracy by 25.7 percentage points. The paper reads this as evidence that examples with different labels must be contextualized together, and that this contextualization happens over relatively short distances in the context window.

```quote
We also consider an adversarial case for example ordering: we sort the examples so that examples with the same label appear together. At small numbers of examples, this has very little impact; if the average number of examples per class is low, label sorting is similar to a random sort. However, as the number of examples grows, label sorting begins to have a dramatic impact on performance. Figure 5 shows the performance of Llama2-32k on Clinic-150 with and without label sorting. As the number of examples in-context increases, the penalty for input sorting increases as well; at 1169-shot ICL, label sorting decreases accuracy by 25.7 percentage points.
```

## Method

Empirical. [[bertsch2024longcontext]] use Llama2-32k on Clinic-150, a classification dataset with 151 labels, and compare the accuracy of a randomly ordered set of demonstrations with the same set sorted by label. Llama2-32k is a version of Llama-2-7b finetuned by TogetherAI for a 32k context window (Appendix H.1). The accuracy is measured with constrained decoding, which restricts every prediction to a valid label (Section 2). Figure 5 plots accuracy against the number of demonstrations for the two orders, and the quoted 25.7-point drop is the difference at 1169 shots.

## Remarks

- The result is an observation on one model and one dataset. The paper reports the same qualitative effect of label sorting as the number of demonstrations grows, but the quoted drop is the Clinic-150 measurement.
- The result is about the order of the demonstrations, not about the labels themselves: the same demonstrations are used in both conditions.
- The paper's interpretation, that contextualization over short distances is what the demonstrations need, is supported by the block-attention experiments of its Section 5; it is a hypothesis about the mechanism, not a separate measurement here.
