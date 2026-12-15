---
type: result
summary: Fine-tuning a transformer trained on synthetic biographies on new individuals collapses its performance on the pre-training individuals within the first few hundred steps, with little new knowledge gained; replay only slows this.
rigor: empirical
provenance: published
source: "[[zucchet2025facts]]"
locator: "Section 4.2, Figure 5"
assumes: ["[[Synthetic biographies of sampled individuals]]", "[[Autoregressive next-token objective]]"]
about: ["[[Conflicting accounts in pretraining]]"]
unreported: ["target", "initialization", "algorithm", "regime"]
models: []
architectures: ["[[Transformers]]"]
shows: ["[[Hallucination]]"]
review: draft
---

A transformer trained on synthetic biographies and then fine-tuned on biographies of new individuals loses its knowledge of the pre-training individuals fast: the attribute loss on pre-training individuals collapses in the first few hundred steps of fine-tuning, while the model acquires very little knowledge of the new individuals in the same steps. A larger number of fine-tuning individuals intensifies the collapse, and replay of pre-training individuals in the fine-tuning mix only partially mitigates it. The paper reads the remarkably stable attention patterns as mostly ruling out attention disruption, and the reproduction on a one-hidden-layer MLP on a toy associative recall task suggests that corruption of the feed-forward associative memories that store the individual-attribute pairs is the main factor.

```quote
We observe a rapid collapse in performance on pre-training data during the initial stages of fine-tuning (first few hundred steps), with very little corresponding acquisition of new knowledge (Figure 5, middle). A larger number of fine-tuning individuals intensifies this effect. [...] Incorporating replay data about pre-training individuals in the fine-tuning set partially mitigates the initial collapse and facilitates the restoration of corrupted knowledge (Figure 5, right).
```

## Method

The 8-layer decoder-only transformer of Section 2 of the paper, trained on biographies of a population of individuals, is fine-tuned on biographies of held-out individuals; the attribute loss on pre-training individuals and on fine-tuning individuals is tracked over fine-tuning steps, with and without replay of pre-training individuals in the fine-tuning set. The MLP reproduction trains a one-hidden-layer multilayer perceptron on a toy associative recall task.

## Remarks

- The collapse is measured as attribute loss on individuals whose knowledge the model acquired during pre-training; the source reports that some knowledge of the pre-training individuals remains after the drop (Appendix F.3, Figure N), but it does not report which of two answers a contradicting fine-tuning fact would overwrite.
- The paper links the behaviour to hallucinations — overconfident predictions on unseen individuals — which emerge simultaneously with the acquisition of knowledge, but the hallucination measurement is on one population and one distribution, and the paper calls it a preliminary exploration.
- The source's fine-tuning is on new individuals, not on new facts about the same individuals, so the setting does not test the overwrite of one answer by a contradicting one.