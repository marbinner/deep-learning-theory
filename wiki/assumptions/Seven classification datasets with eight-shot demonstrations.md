---
type: assumption
summary: Seven natural-language classification datasets — SUBJ, SST-2, TREC, MR, SNLI, RTE and CB — prompted with eight input-label demonstrations followed by a query.
axis: data
source: "[[yang2025localizing]]"
locator: "Section 4"
review: draft
---

The tasks are seven natural-language classification datasets: SUBJ, SST-2, TREC, MR, SNLI, RTE and CB. Each prompt consists of eight input-label demonstrations followed by a query input, in the prompt templates of the source; the models evaluated are Llama3-8B, Llama3.1-8B, Llama3.2-3B, Qwen2-7B, Qwen2.5-32B and Yi-34B, with results reported on Llama3-8B unless stated otherwise.

```quote
Models  We experiment on models with diverse architectures and sizes, including Llama3-8B, Llama3.1-8B, Llama3.2-3B (Grattafiori et al., 2024), Qwen2-7B, Qwen2.5-32B (Yang et al., 2024), and Yi-34B (01. AI et al., 2024). Unless otherwise noted, results are reported on Llama3-8B.

Datasets  We evaluate on the following datasets: SUBJ (Wang and Manning, 2012), SST-2 (Socher et al., 2013), TREC (Li and Roth, 2002), MR (Pang and Lee, 2005), SNLI (MacCartney and Manning, 2008), RTE (Dagan et al., 2005), and CB (De Marneffe et al., 2019). We further include an LLM-generated dataset introduced in Subsection 4.3, with curation details in Appendix D and Appendix K. We also experiment with the SubjQA dataset (Bjerva et al., 2020) in Subsection I.3.

ICL setting  We use 8-shot demonstrations for ICL. For implementation details (models, datasets, prompt templates, etc.), see Appendix D.
```

## Remarks

- The condition fixes the seven classification datasets and the number of demonstrations; a statement that assumes it names the models, the ablation or perturbation, and what it measures.
- [[yang2025localizing]] use the Task Recognition Ratio — the proportion of predictions within the in-context label set — to separate the two components in classification prompts.
