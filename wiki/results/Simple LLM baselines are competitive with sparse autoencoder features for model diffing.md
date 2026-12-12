---
type: result
summary: Across three model-diffing setups, an LLM-based pipeline and an SAE-based pipeline reach comparable held-out accuracy and frequency on the hypotheses they find, and the LLM-based pipeline gives consistently more abstract ones.
rigor: empirical
provenance: published
source: "[[Kempf et al. 2026]]"
locator: "Section 4.3"
assumes: ["[[Model diffing (definition)]]"]
unreported: [target, initialization, objective]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

Two API-only model diffing pipelines, one that extracts, embeds, clusters and summarizes the differences between paired model responses with an LLM, and one that selects the sparse autoencoder features with the largest activation-frequency differences between the two models, were compared on three setups: a finetuned Qwen-2.5-7B-Instruct and a finetuned Gemma-2-9b-it, each against its base, and two revisions of Gemini 2.5 Flash Lite. Across the three experiments, accuracy and frequency are comparable between the methods, with the SAE method's mean accuracy higher on the Gemini comparison (72.3% against 63.4%) and its mean frequency higher on the Gemma comparison; the LLM-based method consistently produces more abstract hypotheses and higher acceptance rates, and the SAE-based hypotheses pinpoint specific tokens or syntax. The source reads the two methods as complementary rather than as one better than the other.

```quote
Across all three experiments, accuracy and frequency are comparable between the diffing methods (Figure 2), but the LLM-based approach consistently produces more abstract hypotheses. Both methods often identify similar behaviors, though SAE hypotheses pinpoint specific tokens or syntax while LLM hypotheses describe the underlying behavioral pattern (Table 1). The LLM-based method also achieves higher acceptance rates, indicating more robust hypothesis generation.
```

## Method

Both methods see only the models' outputs: 1,000 WildChat prompts per method, one response from each model per prompt, and a held-out set of 500 prompts on which an LLM judge measures the frequency and accuracy of each hypothesis. The judge, [[Gemini 2.5 Flash]], is not told which model the hypothesis is expected to align with. Interestingness and abstraction level are rated on a 1 to 5 scale by three LLM autoraters and averaged. The Qwen organism is a Qwen-2.5-7B-Instruct finetuned on risky financial advice to induce emergent misalignment (Section 4.1); the Gemma organism is finetuned to implicitly assume a female user, and neither method detects that ground-truth behaviour: both surface generic quality degradation instead — shorter, less detailed responses with occasional repetition or incomplete outputs (Section 4.1). The source describes the modifications it makes to both pipelines, most notably giving the SAE-based method's feature extraction the prompt context, and refers to Appendix A for the full details.

## Remarks

- The source states the limitation of API-only model diffing itself: a behavioural difference that does not manifest in the models' outputs cannot be surfaced regardless of method (Section 4.1).
- The SAE method's mean accuracy is higher on the Gemini comparison (72.3% against 63.4%) and its mean frequency higher on the Gemma comparison (61.4% against 48.4%, a small sample of 15), though the source describes the accuracy and frequency of the two methods as comparable across the three experiments (Appendix C).
- The source says the methods have not been sufficiently stress-tested to serve as standalone audit techniques, that its framework evaluates only discovered hypotheses and so cannot assess whether true differences go undetected, and that LLM judges can be unreliable.
- The two methods are complementary rather than one better than the other: the source suggests using the SAE-based method for low-level details such as tokens and formatting, and the LLM-based method for abstract behavioural differences.
- The comparison does not include methods that use the models' internals, such as the crosscoder approach of [[Lindsey et al. 2024]].