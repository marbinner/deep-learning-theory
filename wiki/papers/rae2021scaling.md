---
type: paper
title: "Scaling Language Models: Methods, Analysis & Insights from Training Gopher"
authors: [Jack W. Rae, Sebastian Borgeaud, Trevor Cai, Katie Millican, Jordan Hoffmann, Francis Song, John Aslanides, Sarah Henderson, Roman Ring, Susannah Young, Eliza Rutherford, Tom Hennigan, Jacob Menick, Albin Cassirer, Richard Powell, George van den Driessche, Lisa Anne Hendricks, Maribeth Rauh, Po-Sen Huang, Amelia Glaese, Johannes Welbl, Sumanth Dathathri, Saffron Huang, Jonathan Uesato, John Mellor, Irina Higgins, Antonia Creswell, Nat McAleese, Amy Wu, Erich Elsen, Siddhant Jayakumar, Elena Buchatskaya, David Budden, Esme Sutherland, Karen Simonyan, Michela Paganini, Laurent Sifre, Lena Martens, Xiang Lorraine Li, Adhiguna Kuncoro, Aida Nematzadeh, Elena Gribovskaya, Domenic Donato, Angeliki Lazaridou, Arthur Mensch, Jean-Baptiste Lespiau, Maria Tsimpoukelli, Nikolai Grigorev, Doug Fritz, Thibault Sottiaux, Mantas Pajarskas, Toby Pohlen, Zhitao Gong, Daniel Toyama, Cyprien de Masson d'Autume, Yujia Li, Tayfun Terzi, Vladimir Mikulik, Igor Babuschkin, Aidan Clark, Diego de Las Casas, Aurelia Guy, Chris Jones, James Bradbury, Matthew Johnson, Blake Hechtman, Laura Weidinger, Iason Gabriel, William Isaac, Ed Lockhart, Simon Osindero, Laura Rimell, Chris Dyer, Oriol Vinyals, Kareem Ayoub, Jeff Stanway, Lorrayne Bennett, Demis Hassabis, Koray Kavukcuoglu, Geoffrey Irving]
year: 2021
venue: "arXiv preprint"
arxiv: "2112.11446"
summary: Trains six Transformer language models from 44 million to 280 billion parameters on the MassiveText corpus, reports their performance on 152 tasks, and analyses their toxicity, bias and dialogue behaviour.
review: draft
---

## What it shows

- The largest of the six models, Gopher, is a 280-billion-parameter autoregressive Transformer with 80 layers, 128 attention heads, a model width of 16,384 and a 2,048-token context, and the feed-forward width is four times the model width (Sections 3.1 and 3.2, Table 1).
- The report takes a base autoregressive Transformer architecture with two modifications, RMSNorm in place of LayerNorm and a relative positional encoding in place of absolute positional encodings, and tokenizes with SentencePiece, a vocabulary of 32,000 and a byte-level backoff (Section 3.1).
- All six models are trained for 300 billion tokens with Adam, a warmup from $10^{-7}$ to the maximum learning rate over the first 1,500 steps and then a cosine decay of a factor of ten (Section 3.2).
- The training corpus, MassiveText, holds 2.35 billion documents, about 10.5 TB of English text, from web pages, books, news articles and code, sampled non-uniformly during training (Section 3.4, Table 2).
- Gopher improves on the state of the art of the time on 100 of the 124 tasks that have published language-model results, with the largest gains in reading comprehension, fact checking and general knowledge (Section 4).
- The paper analyses toxicity, bias and dialogue behaviour, and reports that larger models generate more toxic continuations when prompted with toxic text but also classify toxicity more accurately (Sections 5 and 6).

## Limits

- The weights are not released: the model card says "We will not make this model available publicly" (Appendix B).
- The model was trained once, so the paper says it cannot estimate the variability of its results by retraining (Appendix B).
- Gopher deviates from the power law that the smaller models of the family follow, which the paper says indicates it is either under-trained or the trend deviates from a power law at that scale (Appendix D.5, Figure A10).
- The paper reports that bfloat16 parameters left many layers stale, and that a float32 copy in the optimizer state mitigated the loss (Appendix C).
