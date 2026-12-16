---
type: result
summary: "Across 18 tasks and seven open language models, extracting a task vector at an intermediate arrow-token hidden state and patching it into a query-only pass keeps about 80–90% of regular in-context learning accuracy."
rigor: empirical
provenance: published
source: "[[hendel2023incontext]]"
locator: "Section 3.4, Figure 4, and Appendix A.2, Table 6"
assumes: ["[[In-context task vector]]", "[[Tasks with input-output demonstrations]]", "[[Next-token prediction on text]]", "[[Autoregressive next-token objective]]"]
unreported: [initialization]
models: []
architectures: ["[[Transformers]]"]
about: ["[[Function vectors]]"]
review: draft
---

Across 18 tasks and seven open language models—LLaMA 7B, 13B and 30B, GPT-J 6B, and Pythia 2.8B, 6.9B and 12B—a forward pass that carries only the query and an [[In-context task vector|in-context task vector]] extracted from the demonstrations retains most of the accuracy of ordinary in-context learning. The paper compares three procedures: regular in-context learning on the demonstrations and query, a baseline on the query and arrow token without demonstrations, and the hypothesis procedure that extracts the arrow token's hidden state at an intermediate layer using a dummy query and patches it into the query-only pass. Across all models and tasks, the hypothesis procedure keeps around 80–90% of regular in-context learning accuracy while the baseline reaches only 10–20%.

```quote
Fig. 4 shows the average accuracy across all tasks of these 3 procedures, for each model. Full results are reported in Tab. 6 in § A.2. Across all models, our procedure maintains around 80-90% of the accuracy of regular ICL, while the baseline reaches only 10-20%. This shows that our proposed separation to $\mathcal{A}$ and $f$ provides a good empirical approximation of the process underlying ICL.
```

## Method

The 18 tasks fall in four categories—algorithmic, translation, linguistic and knowledge—and all have single-token outputs (Sections 3.2 and A.1, Tables 1 and 5). The intermediate layer at which the arrow token's representation is read is chosen for each model on a development set by sweeping layers (Section 3.3, Figures 3 and 7). For the hypothesis procedure, the task vector is computed from a forward pass on the demonstrations, a dummy query $x'$ and the arrow token, then patched at the same layer of the arrow token in a forward pass on the query $x$ and the arrow token alone, equivalent (ignoring positional embeddings) to blocking attention to the demonstrations in those layers (Section 3.1). Accuracy is averaged across tasks; Table 6 reports all models and tasks. The model list and sizes are in Table 4 of Appendix A.

## Remarks

The procedure is an empirical approximation with a free intermediate layer chosen per model, not an exact description of the ordinary forward pass. The paper notes that the accuracy of the conflicting task-vector experiment is slightly lower than regular accuracy, and an alternative that blocks attention to the query instead of using a dummy query gave poor performance (Section 3.1). It focuses on single-token outputs and says more complex in-context learning may require a more elaborate parameterization than one task vector (Limitations). The paper does not report how the models were initialized; it cites earlier papers for them.
