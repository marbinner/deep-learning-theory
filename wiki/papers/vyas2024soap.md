---
type: paper
title: "SOAP: Improving and Stabilizing Shampoo using Adam"
authors: [Nikhil Vyas, Depen Morwani, Rosie Zhao, Mujin Kwun, Itai Shapira, David Brandfonbrener, Lucas Janson, Sham Kakade]
year: 2025
venue: International Conference on Learning Representations (ICLR) 2025
arxiv: "2409.11321"
summary: Shows that Shampoo with the 1/2 power is Adafactor run in the eigenbasis of its preconditioner, and builds SOAP, which runs AdamW in that eigenbasis and trains 360m and 660m language models faster than AdamW and Shampoo.
review: draft
---

## What it shows

- Shows that Shampoo with the power $1/2$, the scalar correction to the per-layer learning rate and dataset averages is equivalent to Adafactor run in the eigenbasis of Shampoo's preconditioner (Claim 1, Algorithms 1 and 2).
- Defines SOAP, which rotates the gradient into the eigenbasis of Shampoo's two Kronecker factors, runs AdamW there, and refreshes the eigenbasis every `f` steps, so that it adds only the preconditioning frequency to the hyperparameters of AdamW (Algorithm 3, Section 4).
- Reports that on decoder-only language models of 360m and 660m non-embedding parameters trained on C4 with a 2m-token batch and a preconditioning frequency of 10, SOAP reduces the number of iterations by at least 40% and wall-clock time by at least 35% compared with AdamW, and both by about 20% compared with a tuned DistributedShampoo (Section 6.1, Figures 1 and 3).
- Reports that for every preconditioning frequency tried from 1 to 100 both SOAP and Shampoo outperform AdamW, that the two are close at frequency 1, and that at higher frequencies the performance of both degrades but SOAP's degrades more slowly than Shampoo's (Section 6.2, Figure 1 right).
- Reports that SOAP requires fewer steps than AdamW at every batch size tried and follows the ideal linear scaling with batch size more closely, which the paper reads as a larger critical batch size for SOAP (Section 6.3, Figure 4).

## Versions

This note follows the arXiv version, arXiv:2409.11321 (v2, 31 January 2025), in its title and author list, because the `quote` block of [[SOAP]] is checked against that text. The ICLR 2025 version is titled "SOAP: Improving and Stabilizing Shampoo using Adam for Language Modeling", and the ICLR 2025 virtual-site record lists seven authors: Nikhil Vyas, Depen Morwani, Rosie Zhao, Itai Shapira, David Brandfonbrener, Lucas Janson and Sham Kakade.

## Limits

The experiments are on language models of 210m, 360m and 660m non-embedding parameters trained for about 20 times as many tokens on C4; the paper says this is two orders of magnitude smaller than recent large language models and that its expectation that the findings carry to larger scales remains to be validated (Section 9). The equivalence of Claim 1 is proved for the idealized algorithms with dataset averages, and the paper says the two algorithms differ once running averages replace dataset averages and the eigenbasis is updated only every `f` steps (Section 4.1). The efficiency gains are measured at 2m-token and 256k-token batches on single-H100 throughput, and the paper calls the smaller-batch comparison a preliminary analysis whose trade-off between batch size and preconditioning frequency may not be optimal (Section 6.3).
