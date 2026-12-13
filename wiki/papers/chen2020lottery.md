---
type: paper
title: "The Lottery Ticket Hypothesis for Pre-trained BERT Networks"
authors: [Tianlong Chen, Jonathan Frankle, Shiyu Chang, Sijia Liu, Yang Zhang, Zhangyang Wang, Michael Carbin]
year: 2020
venue: "Advances in Neural Information Processing Systems 33 (NeurIPS 2020)"
arxiv: "2007.12223"
summary: Finds matching subnetworks at 40% to 90% sparsity in pre-trained BERT on GLUE and SQuAD tasks, trained from the pre-trained initialization, and finds the masked language modeling subnetwork universal in transfer.
review: draft
---

## What it shows

- Finds [[Winning ticket|winning tickets]] in BERT-base for a range of downstream tasks at sparsities from 40% (SQuAD) to 90% (QQP and WNLI), trained in isolation from the pre-trained initialization ([[Pre-trained BERT contains winning tickets found at its initialization]]): a deviation from prior NLP work, where matching subnetworks emerge only after some training.
- Finds that the specific pruned weights and the pre-trained initialization both matter: a random pruning mask or randomly reinitialized weights of the same mask fall far below the ticket, by 15 to 21 percentage points on MNLI at its highest ticket sparsity.
- Finds that rewinding does not notably improve performance on any downstream task, and in some cases (STS-B, RTE) drops the subnetwork below matching, so much that it is no longer a winning ticket even within the paper's two percentage point margin.
- Finds that subnetworks found for one downstream task transfer to other tasks in a limited fashion if at all, and where they do it is the exception: of the eleven tasks the paper considers, subnetworks from only three source tasks transfer to more than two other tasks. The subnetwork found on the masked language modeling task, the pre-training task, is universal in the sense that its transfer performance matches same-task performance in all cases.

## Limits

- The initialization is the pre-trained BERT weights, not a random draw: the conjecture of [[frankle2019lottery]] is about randomly initialized networks, and this setting lies outside it.
- A subnetwork counts as a winning ticket when the performance of the full model is within one standard deviation of its own, a looser criterion than an exact match.
- The tickets are found by [[Iterative magnitude pruning|iterative magnitude pruning]] run on the downstream task or on the masked language modeling task, so the search presupposes the dense pre-training the conjecture does not.
- The experiments cover BERT-base only, on text classification and extractive question answering.
