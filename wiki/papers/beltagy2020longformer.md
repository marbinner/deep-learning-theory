---
type: paper
title: "Longformer: The Long-Document Transformer"
authors: [Iz Beltagy, Matthew E. Peters, Arman Cohan]
year: 2020
venue: "arXiv preprint"
arxiv: "2004.05150"
summary: Introduces the Longformer, whose self-attention combines a sliding window of fixed size around each token with global attention on a few chosen tokens, so that the cost grows linearly with the sequence length.
review: draft
---

## What it shows

- Defines [[Sliding-window attention]]: each token attends to half the window on each side, the computation grows as the sequence length times the window size, and the receptive field of the top layer is the window size times the number of layers (Section 3.1).
- Adds a dilated sliding window, which inserts gaps of a fixed size between the positions of the window and multiplies the receptive field by the dilation, and global attention on a few pre-selected positions, which is symmetric: the chosen tokens attend to the whole sequence and the whole sequence attends to them (Section 3.1).
- Reports that the attention pattern can replace the self-attention of a pretrained transformer without changing the architecture, and that continued masked-language-model pretraining of RoBERTa with a window of 512 reaches a development bits-per-character of 1.705 for the base model and 1.358 for the large one (Section 5, Table 5).
- Reports state-of-the-art character-level language modeling on text8 and [[enwik8]], with test bits-per-character of 1.10 and 1.00 for the small models (Section 4.2.1, Table 2).
- Reports that Longformer-base beats RoBERTa-base on WikiHop, TriviaQA, HotpotQA, OntoNotes, IMDB and Hyperpartisan, with the largest gains on the long-context tasks (Section 6.4, Table 7).
- Introduces the Longformer-Encoder-Decoder (LED), which uses the local and global attention in its encoder and full attention in its decoder, and reports state-of-the-art ROUGE on the arXiv summarization dataset (Section 7, Table 11).

## Limits

- The attention pattern is evaluated on encoder-style masked-language-model pretraining and on character-level autoregressive language modeling; the paper's pretrained model is encoder-only (Section 5), and its encoder-decoder model LED is initialized from BART with no additional pretraining (Section 7), while its decoder-only experiments are character-level language models of 41M and 102M parameters (Section 4.2.1, Tables 2 and 3).
- The paper reports the sliding window as one component of a pattern that also uses global attention, and its ablations find that removing global attention and the separate global projections lowers WikiHop accuracy from 73.8 to 65.5 (Section 6.5, Table 10), which the paper reads as evidence that global attention and the separate global projections help.
- The implementation of the dilated pattern needs a banded matrix multiplication that the deep-learning libraries do not provide, and the paper's fast version is a custom CUDA kernel (Section 3.2, Appendix A).
