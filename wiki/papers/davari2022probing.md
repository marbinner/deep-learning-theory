---
type: paper
title: "Probing Representation Forgetting in Supervised and Unsupervised Continual Learning"
authors: ["MohammadReza Davari", "Nader Asadi", "Sudhir Mudur", "Rahaf Aljundi", "Eugene Belilovsky"]
year: 2022
venue: "CVPR 2022"
arxiv: "2203.13381"
summary: Measures representation forgetting in continual learning with optimal linear probes on frozen features and proposes fast remembering with supervised contrastive representations and nearest-mean-of-exemplars classifiers.
review: draft
---

## What it shows

- **Linear probes show less forgetting than observed accuracy.** Across ImageNet transfer, SplitCIFAR100 and SplitMiniImageNet sequences, linear-probe accuracy on earlier tasks falls much less than the accuracy of the trained head under naive fine-tuning (Section 4.1, Figures 2–4); for the 200-task ImageNet32 sequence the paper reports linear-probe accuracy (Section 4.1, Figure 6).
- **Depth-wise probes.** On a two-task SplitCIFAR10 sequence with ResNet and VGG, task-1 observed accuracy falls from 85% to 63.64% for ResNet after learning task 2, while the largest linear-probe drop at the last block is 5.72% and early blocks are nearly unchanged or improve (Section 4.4, Table 7).
- **Capacity under the probe lens.** Linear probes reveal that wider models reduce representation forgetting more clearly than observed accuracy shows, and in the offline setting deeper models also reduce it (Tables 4–5); in the online setting deeper models have degraded linear-probe accuracy (Section 4.2).
- **Fast remembering with few exemplars.** Sequential fine-tuning with the supervised contrastive loss followed by a nearest-mean-of-exemplars classifier built from five samples per class reaches 48.0% task-1 accuracy and 53.9% average accuracy at the end of a ten-task SplitCIFAR100 sequence, against 20.8% and 35.5% for cross-entropy fine-tuning (Section 4.3, Table 6).

## Limits

- Linear-probe accuracy is a proxy for knowledge retained in the representation, and task performance may not capture all aspects of knowledge retention (Limitations and Future Work).
- The experiments focus on the task-incremental setting and do not consider the class-incremental setting (Limitations and Future Work).
- The paper reports results on a limited set of image task sequences and notes that more distant tasks may be needed to understand representation forgetting fully (Limitations and Future Work).
