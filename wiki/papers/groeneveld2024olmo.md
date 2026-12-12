---
type: paper
title: "OLMo: Accelerating the Science of Language Models"
authors: ["Dirk Groeneveld", "Iz Beltagy", "Pete Walsh", "Akshita Bhagia", "Rodney Kinney", "Oyvind Tafjord", "Ananya Harsh Jha", "Hamish Ivison", "Ian Magnusson", "Yizhong Wang", "Shane Arora", "David Atkinson", "Russell Authur", "Khyathi Raghavi Chandu", "Arman Cohan", "Jennifer Dumas", "Yanai Elazar", "Yuling Gu", "Jack Hessel", "Tushar Khot", "William Merrill", "Jacob Morrison", "Niklas Muennighoff", "Aakanksha Naik", "Crystal Nam", "Matthew E. Peters", "Valentina Pyatkin", "Abhilasha Ravichander", "Dustin Schwenk", "Saurabh Shah", "Will Smith", "Emma Strubell", "Nishant Subramani", "Mitchell Wortsman", "Pradeep Dasigi", "Nathan Lambert", "Kyle Richardson", "Luke Zettlemoyer", "Jesse Dodge", "Kyle Lo", "Luca Soldaini", "Noah A. Smith", "Hannaneh Hajishirzi"]
year: 2024
venue: "Proceedings of the 62nd Annual Meeting of the Association for Computational Linguistics (Volume 1: Long Papers), pages 15789–15809"
arxiv: "2402.00838"
doi: 10.18653/v1/2024.acl-long.841
summary: "Introduces OLMo, the Allen Institute for AI's truly open language model, released with its weights, training data, Dolma, and code and logs, and describes the architecture and training of its 1B and 7B models and the tuning of the 7B model."
review: draft
---

## What it shows

- **OLMo is released as a truly open language model**: alongside the model weights, the training and evaluation code, the training logs and the training data, the Dolma corpus, are all open ([[groeneveld2024olmo]], Abstract, Section 1); all code and weights are under the Apache 2.0 license (Section 1).
- **The OLMo-7B is a decoder-only transformer with 32 layers, 32 attention heads and a hidden width of 4096, trained on 2.46T tokens of Dolma** (Section 2.1, Table 1, Section 4); its architecture has no biases, uses the non-parametric layer norm, the [[SwiGLU]] activation with an activation hidden size of 11,008 (input dimension 22,016), [[RoPE]], and a vocabulary of 50,280 tokens whose embedding matrix is padded to 50,304 (Section 2.1, Table 5 of Appendix A).
- **The 7B model is pretrained with AdamW** (betas 0.9 and 0.95, epsilon 1.0E-5), a warmup of 5000 steps and a linear decay of the learning rate to a tenth of its peak, a constant global batch of about 4M tokens (2048 instances of 2048 tokens), gradient clipping at global norm 1.0, and mixed-precision training with the operations outside the softmax in bfloat16 and the softmax, the sharded weights and the optimizer state in full precision, gradients reduced across GPUs in full precision (Section 3, Table 1, Table 5 of Appendix A).
- **OLMo-7B is competitive with the comparable models the report lists**: in the report's zero-shot evaluation of its eight core tasks it averages 69.3, and the report finds it competitive against all the comparable models, noting that the StableLM 1.6B it lists is significantly larger and was trained on unknown data (Section 4, Table 3).
- **The 7B model is adapted to a chat assistant by instruction finetuning on the Tülu V2 SFT mix and then direct preference optimization on distilled preference data** (Section 2.3, Appendix D).

## Limits

- The report is a system paper: it gives the architecture, the training recipe and the evaluations of OLMo, but no theory, and its evaluations are zero-shot benchmarks at the 7B scale (Sections 2.4, 4).
- The report does not state an exact parameter count for the 7B model, only its rounded name (Table 1 gives the size components; the model name says 7B).
- The report prints the hidden dimension of the 7B model as 4086 in Table 1, where Table 5 of Appendix A, the configuration of the released weights and the rest of the report give 4096; the entry [[OLMo 7B]] follows the configuration.
- The author list above is the arXiv record's, which gives the full names (Pete Walsh, Ananya Harsh Jha, Matthew E. Peters, Will Smith, Noah A. Smith); the record of the venue the note names (the ACL Anthology's BibTeX for the same DOI) gives the shorter forms (Evan Walsh, Ananya Jha, Matthew Peters, William Smith, Noah Smith), the same people. The note carries the arXiv forms, as the house rule asks for full names.