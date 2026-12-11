---
type: paper
title: "Griffin: Mixing Gated Linear Recurrences with Local Attention for Efficient Language Models"
authors: [Soham De, Samuel L. Smith, Anushan Fernando, Aleksandar Botev, George Cristian-Muraru, Albert Gu, Ruba Haroun, Leonard Berrada, Yutian Chen, Srivatsan Srinivasan, Guillaume Desjardins, Arnaud Doucet, David Budden, Yee Whye Teh, Razvan Pascanu, Nando De Freitas, Caglar Gulcehre]
year: 2024
venue: "arXiv preprint"
arxiv: "2402.19427"
summary: Introduces the Griffin architecture, which alternates blocks of a gated linear recurrence (the RG-LRU) with blocks of local sliding-window attention, and shows that it scales as efficiently as transformers.
review: draft
---

## What it shows

- Griffin is a hybrid architecture of residual blocks whose temporal-mixing blocks alternate two recurrent blocks with one local sliding-window attention block; Hawk uses the recurrent block in every layer (Section 2.3).
- A residual block applies RMSNorm, then the temporal-mixing block, and adds a skip connection; it then applies RMSNorm, the MLP block and another skip connection, so the normalization is pre-norm (Section 2.1).
- The MLP is gated: two linear branches of output width three times the model width, a GELU on one branch, their element-wise product, and a final linear layer back to the model width (Section 2.2).
- The attention blocks use multi-query attention with a fixed head dimension and rotary position embeddings, and no absolute positional embeddings (Section 2.3).
- The RG-LRU has a recurrence gate and an input gate, each a sigmoid of an affine function of the input, a diagonal recurrent weight raised to a power set by the recurrence gate with a constant of 8, and a hidden state updated as the gated previous state plus the square root of one minus the gate squared times the gated input (Section 2.4, Equations 1 to 4).
- The recurrent block applies a separable Conv1D of width 4 and the RG-LRU on one branch, a GELU on the other, multiplies them, and applies a final linear layer (Section 2.3).
- Griffin and Hawk scale as efficiently as transformers, extrapolate to longer sequences than they were trained on, and achieve higher decoding throughput than an MQA transformer at long sequence lengths (Sections 3, 5 and 6).

## Limits

- The scaling study is run at up to 14B parameters and 300B tokens on MassiveText with a sequence length of 2,048, not at the scale or on the data of a released model.
- The paper trains with AdamW but tunes the learning rate, weight decay and second-moment decay by scaling rules fitted on small models; it gives no recipe for a specific large run.
- The copy and retrieval experiments show that Hawk and Griffin do worse than transformers on some tasks without fine-tuning, and that Griffin's retrieval degrades once the context exceeds its local attention window.
- The paper is about the architecture and its scaling, not about a particular released checkpoint or its instruction tuning.
