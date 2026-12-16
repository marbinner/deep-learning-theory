---
type: result
summary: On three text classification datasets and three frozen language models, rectification fine-tuned on sequences from a clean subset keeps in-context accuracy across noisy retrieval rates from 0 to 0.5 and beats correction.
rigor: empirical
provenance: published
source: "[[kang2024incontext]]"
locator: "Sections 4.1 and 4.2, Tables 1 and 3"
assumes: ["[[Noisy retrieval set with a small clean subset]]", "[[Uniform label flipping in a retrieval set]]", "[[Rectification on demonstration sequences]]", "[[Negative log-likelihood loss on label tokens]]"]
architectures: ["[[Transformers]]"]
uses: ["[[In-context learning (definition)]]"]
unreported: [initialization]
review: draft
---

On MRPC, SST-5 and Tweet, with GPT2-Neo 2.7B, Llama2-7B and Mistral-7B as frozen inference models and ten retrieved demonstrations per prompt, rectification fine-tuned on sequences of noisy demonstrations drawn from a clean subset maintains classification accuracy across [[Uniform label flipping in a retrieval set|uniform noise rates]] from 0 to 0.5 and outperforms correction under the EPR and TopK-BERT retrievers. The paper compares rectification with correction, weighting, reordering and selection; correction overwrites demonstration labels with a BERT classifier's predicted decision, while weighting, reordering and selection use its confidence scores, and the BERT classifier is fine-tuned on the clean subset.

```quote
On the other hand, the rectification method shows superior performance over baseline methods, effectively defending the performance against noisy labels.

For Llama2-7B and Mistral-7B, we report the performance of the correction and the rectification method.
These LLMs show better noise robustness at lower noise rates, Llama2-7B on SST-5 or Mistral-7B on Tweet with the EPR retriever for instance.
However, their robustness is not consistent across datasets or retrievers.
For example, we found that the EPR mostly retrieves non-hate demonstrations for evaluation queries, which induce lower performance but higher robustness.
On the other hand, the TopK-BERT retrieves more balanced demonstrations, resulting in a clear drop in accuracy as the noise rate increases.
Regardless of these variations, the rectification method consistently maintains accuracy across noise rates and outperforms the correction method.
```

## Method

Empirical. [[kang2024incontext]] build a corrupted retrieval set from the training splits of MRPC (3,668 examples), SST-5 (8,534) and Tweet (9,000) and sample a clean subset equal to 10% of each training set (Section 4, Table 2). They prompt GPT2-Neo 2.7B, Llama2-7B and Mistral-7B with 10 demonstrations per query. Rectification fine-tunes GPT-2-large for 10 epochs with batch size 2, learning rate $10^{-4}$ and LoRA on sequences of 10 demonstrations from the clean subset with added label noise (Section 4.1). Baselines train BERT-base-uncased on the clean subset for 30 epochs with batch size 64 and learning rate $5\times10^{-5}$.

## Remarks

- Every method in the comparison requires trusted labels: the baselines from the clean subset and rectification from noisy sequences built from it. The result therefore shows what a small clean subset buys, not how a model could infer reliability from unlabelled overlap.
- The paper reports that rectification also has smaller standard deviation across ten random seeds than leaving the prompt unmodified (Section 4.3, Table 3).
