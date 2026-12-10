---
type: paper
title: "Amnesic Probing: Behavioral Explanation with Amnesic Counterfactuals"
authors: [Yanai Elazar, Shauli Ravfogel, Alon Jacovi, Yoav Goldberg]
year: 2021
venue: "Transactions of the Association for Computational Linguistics, 9:160–175"
arxiv: "2006.00995"
doi: 10.1162/tacl_a_00359
summary: Removes linguistic properties from BERT's representations with iterative nullspace projection and measures the change in word prediction, finding that probe accuracy does not track a property's importance for the task.
review: draft
---

## What it shows

- Proposes amnesic probing: remove a property `Z` from a representation with iterative nullspace projection (INLP), which trains linear probes and projects out the directions they use, and compare the model's accuracy and the Kullback–Leibler divergence of its output distribution before and after, against a control that removes the same number of random directions (Sections 2 and 3.3).
- Finds on BERT-base that all six studied properties are decodable well above majority by a linear probe, but that removing dependency and fine-grained part-of-speech information lowers word-prediction accuracy by 87.0 and 81.8 points in the non-masked setting, removing coarse part-of-speech and named-entity information lowers it by 32.2 and 10.8 points, and removing phrase-boundary information raises it by 0.21 and 0.32 points (Section 4 and Table 1).
- Reports that probe accuracy and the measured importance of a property are not correlated (Spearman correlation reported as 8.5, p = 0.871), so high probing performance does not entail that the information is used in a later part of the network (Section 4).
- Finds differences between the masked and the non-masked input, and among the fine-grained values of a property: removing coarse part-of-speech information costs 65.66 points of accuracy on determiners, and 6.91 on numerals, in the masked setting (Section 6 and Table 3; the text gives 65.65 for the determiners).

## Limits

The analysis is of BERT-base-uncased, on English data, with linear removal only: INLP removes the directions that linear classifiers find, and the paper says the removed information is an approximation of the abstract property. The number of removed directions differs between properties, which the paper says prevents comparing how important one property is against another. Restoring the property to the representation recovers the model's performance in most but not all cases, so some unrelated information is removed together with the property.