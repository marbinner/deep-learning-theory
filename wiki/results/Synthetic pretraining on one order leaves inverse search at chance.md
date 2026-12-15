---
type: result
summary: Transformers trained from scratch on synthetic biographies whose facts appear in one order score near zero at inverse search — naming a person from their attributes — at every model size and with every augmentation the paper tries.
rigor: empirical
provenance: published
source: "[[allen2023physics]]"
locator: "Result 7, Section 5"
about: ["[[Reversal curse]]"]
assumes: ["[[Autoregressive next-token objective]]"]
unreported: [data, target, initialization, algorithm, regime]
models: []
architectures: ["[[Transformers]]"]
shows: ["[[Reversal curse]]"]
review: draft
---

On the synthetic biography corpus `bioS` — 100k fictitious individuals, each described by six biographical sentences built from six attributes with the person's name always the first tokens — transformers are trained from scratch with next-token prediction, and tested on knowledge tasks in both orders: the main body uses 12-layer 768-dim GPT-2, and the appendix shows the same results for 12-layer 768-dim Llama on the 100k corpus and for 2x and 5.5x larger GPT-2/Llama/Mistral architectures on 10x to 50x larger datasets, downsized from the commercial Llama and Mistral models. Inverse search — predicting the name from the attributes, the reverse of the order the facts were written in — stays at near-zero accuracy for every model family and size, even on the simplest task, even with the BIO+QA mixed training approach, and even with strong knowledge augmentation of the pretraining data; the paper reports that only writing the corpus with the attributes in reverse order lifts the accuracy to forward-task levels — which turns the inverse task into a forward one, and which the paper notes is no longer inverse knowledge search — and its Result 9 lists RAG, a "rewrite" prompt and line numbers as other ways to improve inverse search.

```quote
Models have near-zero accuracy to inverse knowledge search in ${\mathcal{P}_{\mathsf{test}}}$, even for the simplest task all_to_first, even with the BIO+QA mixed training approach, and even with strong pretrain data knowledge augmentation. [...] In conclusion, our findings underscore a fundamental limitation of generative language models: they cannot perform inverse knowledge search, period. This is due to its left-to-right autoregressive training design. If the model learns "A equals B" it cannot infer "B equals A" unless it is also in the training data.
```

## Method

The models are trained from scratch on `bioS` and its augmented variants by next-token prediction, and evaluated on forward and inverse knowledge tasks over held-out individuals; the inverse-search accuracies of Result 7 and the reverse-order comparison of Result 8 are reported in the paper's Figures 6 and 7.

## Remarks

- The paper attributes the failure to the left-to-right autoregressive training design, and reports that a bidirectional model like BERT does not mitigate it.
- Result 8 of the same paper shows GPT-3.5 and GPT-4 failing the same search on real text — GPT-4 predicts the next sentence of Pride and Prejudice with 65.9% accuracy but the preceding sentence with 0.8% — which the paper calls illustrative, since the training contents of these models are unknown.
- The corpus is synthetic and the models are small; what the result says about pretraining on real text is what the illustrative GPT-4 experiment suggests, not what it measures.