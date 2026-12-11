---
type: paper
title: "Parallel Algorithms Align with Neural Execution"
authors: ["Valerie Engelmayer", "Dobrik Georgiev", "Petar Veličković"]
year: 2024
venue: "Proceedings of the Second Learning on Graphs Conference (LoG 2023), PMLR 231"
arxiv: "2307.04049"
summary: Defines the node and edge efficiency of a neural executioner of an algorithm, proves sequential algorithms force O(1/n) node efficiency on a GNN while parallel ones reach O(1), and shows parallel tasks train faster on CLRS.
review: draft
---

The authors are as the paper's own title page names them: Valerie Engelmayer, Dobrik Georgiev and Petar Veličković. The PMLR record of the published version splits the second name as "Dobrik Georgiev Georgiev" in its BibTeX; this note follows the paper's own record.

## What it shows

- Reads a GNN as a parallel processor array: the width corresponds to the number of processors and the depth to the time, with the capacity of the network the product of the two, following Loukas's analogy (Section 2.4).
- Defines the node efficiency of a GNN executing an algorithm as the sequential complexity divided by the capacity, and the edge efficiency as the worst-case share of active edges over the layers (Definitions 2 and 3), and proves that under its Assumption 1 — one constant-time operation per node per layer — a sequential algorithm of complexity `C` on a graph of $n$ nodes forces node efficiency $O(1/n)$ and edge efficiency $O(1/m)$, while an efficient parallel algorithm reaches node efficiency $O(1)$ and edge efficiency $O(n/m)$ (Corollary 1).
- Reports on the CLRS framework that parallel versions of three tasks — parallel search against binary search, odd-even transposition sort against bubble sort, and the divide-and-conquer strongly connected components algorithm against Kosaraju's — cut training time by factors of more than 2, by less than a quarter of the time (a factor of four or more), and by more than 2 respectively, and reach better out-of-distribution micro-F1, with parallel search perfect on every architecture tried (Table 2, Figure 5).
- Notes that neural efficiency only loosely correlates with predictive performance: low efficiency can harm accuracy but high efficiency does not necessarily help, since correctly parameterising redundant computation is one of many aspects that make a function hard to learn (Section 6).

## Limits

The efficiency corollary follows from the assumption that one constant-time operation is executed per node per layer, which the paper itself calls "not entirely unproblematic": a single random-access instruction may need a whole subnetwork to approximate, and one neural step can process all the incoming edges of a node at once, so the correspondence between capacity and the time-processor product is not strict (Sections 3 and 6). The experiments are on three tasks of the CLRS framework with hidden size 128 and three seeds, and the sorting comparison has large standard deviations. The paper measures training time and accuracy, not sample complexity.
