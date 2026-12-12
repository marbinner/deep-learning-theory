---
type: paper
title: "In-Context Learning with Long-Context Models: An In-Depth Exploration"
authors: [Amanda Bertsch, Maor Ivgi, Emily Xiao, Uri Alon, Jonathan Berant, Matthew R. Gormley, Graham Neubig]
year: 2025
venue: NAACL 2025
arxiv: "2405.00200"
summary: "Studies in-context learning with thousands of demonstrations on long-context models, finding it an effective alternative to retrieval and short-context ICL, less sensitive to example order, and hurt by grouping examples by label."
review: draft
---

## What it shows

- On five classification datasets with up to 151 labels and one summarization dataset, in-context learning improves as the number of demonstrations grows to 1000 and beyond, with gains of up to 50.8 points from 10 to 1000 demonstrations for Llama2-80k (Section 3.2, Table 2).
- Retrieval of relevant demonstrations outperforms random selection at short contexts, but the advantage shrinks with more demonstrations, and at 2000-shot ICL on TREC the penalty for a single random set is 1.8 points (Section 3.2).
- LoRA fine-tuning generally does not exceed long-context in-context learning, while full fine-tuning with far more data can; on Clinic-150, with 151 labels, neither beats in-context learning at the same number of examples (Section 3.3).
- Sensitivity to example order weakens with longer context: fewer than half as many labels change under shuffling at 1000 shots as at 10 shots (Section 4, Figure 4).
- Sorting the demonstrations so that examples of the same label are adjacent hurts performance increasingly with the number of demonstrations; at 1169-shot ICL on Clinic-150 it lowers accuracy by 25.7 percentage points (Section 4, Figure 5).
- Encoding the demonstrations with block-sparse attention that removes almost all long-range attention between them recovers nearly the same performance, with 95% of full attention recovered at a block of 50 examples on Banking-77 (Section 5, Figure 8).
- The paper reads this as evidence that long-context in-context learning mostly retrieves relevant demonstrations at prediction time rather than building a decision boundary over the whole set (Sections 5 and 7).

## Limits

- The experiments use open models of 7B to 8B parameters, mostly the Llama-2 family, with contexts up to 80K tokens; frontier models are tested only on Clinic-150 (Section 4 and Section 8).
- The tasks are mainly classification, with one summarization dataset, and the paper says care is needed in generalizing to other tasks (Section 8).
- The mechanism is inferred from the block-attention experiments and retrieval comparisons; the paper states it as a hypothesis supported by those results, not as a proved mechanism (Section 5).
