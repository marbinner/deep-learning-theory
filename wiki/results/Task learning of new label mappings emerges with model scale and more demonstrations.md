---
type: result
summary: Under abstract labels with minimal prompts, small language models stay near the random baseline while large ones follow the new mappings, reaching Gold accuracy for OPT-66B and davinci at 16 examples.
rigor: empirical
provenance: published
source: "[[pan2023what]]"
locator: "Section 4.1 and Figure 2"
about: ["[[Learning a task or recognizing one]]", "[[In-context learning]]"]
shows: ["[[Task learning]]"]
assumes: ["[[Causal language modeling on natural text]]", "[[Sixteen natural-language classification datasets with controlled label mappings]]"]
unreported: [initialization, algorithm]
architectures: ["[[Transformers]]"]
review: draft
---

On the same 16 natural-language classification datasets and the GPT-3, LLaMA and OPT families of [[pan2023what]], the Abstract setting uses minimal prompts and replaces labels with a fresh random bijection to abstract characters that the inputs never co-occurred with in pretraining, so only the input-label pairs can carry the task. Small models perform roughly the same across all numbers of demonstrations, and Abstract mostly underperforms Random for small models or few examples. Larger models improve with model size and with the number of demonstrations: with only 16 examples, OPT-66B and davinci match Gold performance while using a new label mapping, and LLaMA-65B improves with size and number of examples though it does not reach Gold. The paper concludes that task learning is enabled by scale and further improves with more demonstrations.

```quote
We observe that TL is dependent on model sizes:
smaller models perform roughly the same across all numbers of demonstrations (see Figure 6).
On the other hand, larger models can utilize the provided mapping information and perform TL,
as Abstract (TL) performance increases drastically with larger sizes (first row of Figure 2).
When using a larger model, the results also improve as the number of demonstration increases (second row of Figure 2).
With only $16$ examples, OPT-66B and davinci are able to match the performance of Gold while using a new label mapping. While LLaMA-65B’s Abstract is not as competitive as its Gold, the trend of improving Abstract performance with larger size s or larger $K$ is clear.
This suggests that
TL is only enabled by scales and
further improves with more demonstrations.
```

## Method

Empirical. The setup is that of [[Task recognition from random-label demonstrations appears at all model scales]], with the Abstract treatment of [[Sixteen natural-language classification datasets with controlled label mappings]]: minimal prompts with no task instruction, and labels replaced by a new random bijection to numbers, letters or symbols for each prompt (Sections 2 and 3.3). Figure 2 reports averaged accuracy over the 16 datasets and variance across three prompt templates; the main results use number labels (Section 3.3).

## Remarks

- Abstract labels remove both the natural-language task instruction and the semantic meaning of the label space, so the model cannot rely on the label set or the template; it has to follow the demonstrated pairings. This is the operational test of [[Task learning]].
- The trend generalizes across number, letter and symbol labels, and is flatter for natural language inference than for sentiment analysis, which the paper attributes to task difficulty (Sections 4.2 and 4.3).
- The paper says the mechanism by which models learn the abstract mapping is not identified, and notes that mapping the demonstrations back to pretraining concepts could still count as an advanced form of task recognition (Limitations).
