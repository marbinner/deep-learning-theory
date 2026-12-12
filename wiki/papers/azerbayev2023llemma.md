---
type: paper
title: "Llemma: An Open Language Model For Mathematics"
authors: [Zhangir Azerbayev, Hailey Schoelkopf, Keiran Paster, Marco Dos Santos, Stephen McAleer, Albert Q. Jiang, Jia Deng, Stella Biderman, Sean Welleck]
year: 2023
venue: "International Conference on Learning Representations (ICLR) 2024"
arxiv: "2310.10631"
summary: Releases the Proof-Pile-2, a 55B-token mixture of mathematical web text, scientific papers and mathematical code, and trains Llemma, 7B- and 34B-parameter models obtained by continuing to pretrain Code Llama on it.
review: draft
---

## What it shows

- The Proof-Pile-2 is a 55B-token mixture of scientific papers, web data containing mathematics and mathematical code, with a knowledge cutoff of April 2023 except for the Lean proofsteps subset (Section 2.1, Table 8). Its parts are the 11B-token AlgebraicStack of mathematical source code from 17 languages, the 15B-token OpenWebMath web subset, the 29B-token ArXiv subset of RedPajama, and Lean proofsteps extracted from Mathlib 4 (Section 2.1, Appendix B).
- The Llemma models are Code Llama models continued on the Proof-Pile-2 with a standard autoregressive language modeling objective: the 7B model for 200B tokens (42,000 steps at a global batch size of 4 million tokens, a 4096-token context, learning rate warmed up to $1\cdot 10^{-4}$ over 500 steps then cosine decay), the 34B model for 50B tokens (12,000 steps, same batch and context, peak learning rate $5\cdot 10^{-5}$), in bfloat16 on 256 A100 GPUs (Section 2.2).
- The Llemma-7b and Llemma-34b models are a new state of the art among publicly released base models on MATH, outperforming the closed Minerva suite on an equi-parameter basis, and are capable of tool use and formal theorem proving without further finetuning (Section 1, Section 3).
- The authors release the models, the Proof-Pile-2 and the code to replicate the experiments (Section 1, Section 2.1).

## Limits

- The training of Llemma-7B ended at 42,000 steps after NaN losses, against a scheduler length of 48,000 steps, and the authors attribute this to possibly unstable optimization or hardware failures without verifying the cause (Section 2.2).
- Before training Llemma 7B, the paper contracted the RoPE base period of the Code Llama 7B initialization from $\theta=1{,}000{,}000$ to $\theta=10{,}000$, so that long-context finetuning can be repeated on the trained model; the authors leave actually doing so to future work (Section 2.2). Due to compute constraints they could not verify that training Llemma 34B with a contracted base period would avoid a performance penalty, so Llemma 34B preserved $\theta=1{,}000{,}000$ (Section 2.2).
- The training corpus of LLaMA 2 is undisclosed, so the general-language part of the training mixture uses the Pile as a surrogate (Section 2.1).
