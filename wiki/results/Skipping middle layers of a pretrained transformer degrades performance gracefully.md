---
type: result
summary: In frozen pretrained transformers including Llama 2 7B and BERT-Large, skipping middle layers degrades benchmark performance gradually, while skipping early layers is catastrophic.
rigor: empirical
provenance: published
source: "[[sun2024transformer]]"
locator: "Section 3.2 and Figure 4; Appendix A.1"
assumes: ["[[A pretrained transformer language model]]", "[[Initialization from a pretrained language model]]"]
unreported: [data, target, objective, algorithm, regime]
shows: ["[[Layer redundancy]]"]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

In frozen pretrained transformers, sending the output of a middle layer directly to a later layer while skipping the layers between them degrades performance gradually as more layers are skipped. The source reports graceful degradation for Llama 2 7B and BERT-Large in its main skipping experiment, and reports for Llama2-7B (Figure 2) that skipping early layers has a catastrophic effect. Appendix A.1 reports similar retained-performance trends across Llama 2 7B, 13B and 70B; Appendix A.5 reports that Mistral-7B follows a similar trend while Pythia-6.9B is less robust, especially to layer order. No fine-tuning is used for the Llama2 experiments; the BERT-Large GLUE evaluation in the main text includes a standard fine-tuning step, with a frozen-BERT variant reported in Appendix A.9.

```quote
To further test whether the reorientation space for middle layers is truly shared (in addition to having close cosine similarity), we experiment with skipping layers. That is, we send the output of the $N$th layer directly into the input of layer $N+M$ (where $M>1$), thereby “skipping” $M-1$ layers, as illustrated in Figure 1(a). Recall that we perform no fine-tuning during our experiments. [...] For this (and related) experiments, we execute the first and last $N-1$ layers as normal, skipping (or later modifying) layers $N+1$ through $T-N$, where $T$ is the total number of layers in the model. Figure 4 shows that performance for many of our benchmarks has graceful degradation for both Llama2-7B and BERT-Large. [...] This result suggests that the answer to whether all the layers are necessary is: No, at least a few middle layers can be dropped without catastrophic failure.
```

## Method

Empirical. The source evaluates frozen pretrained checkpoints of Llama2-7B (32 layers), Llama2-13B (40 layers), Llama2-70B (80 layers), BERT-Large (24 layers), and in Appendix A.5 Mistral-7B and Pythia-6.9B. The first and last few layers run normally, while the output of layer `N` is sent to the input of layer `N+M`, skipping the layers between. The benchmarks are ARC, HellaSwag, GSM8K, WinoGrande and LAMBADA for Llama2, reported as a normalized median across benchmarks, and GLUE tasks for BERT-Large, whose evaluation includes a standard fine-tuning step. The paper reports graceful degradation as the number of skipped layers grows, and reports for Llama2-7B (Figure 2) that skipping early layers is catastrophic. Appendix A.1 reports similar trends across Llama2-7B, 13B and 70B.

## Remarks

- The paper says at least a few middle layers can be dropped without catastrophic failure, not that all middle layers can be dropped; the first and last few layers remain important.
- The BERT-Large GLUE evaluation in the main text includes a standard fine-tuning step; Appendix A.9 reports a frozen-BERT evaluation in which only an additional output layer adapts. The Llama2 experiments keep the model frozen.
