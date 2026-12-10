---
type: paper
title: "Reducing the Dimensionality of Data with Neural Networks"
authors: [Geoffrey E. Hinton, Ruslan Salakhutdinov]
year: 2006
venue: "Science, 313(5786):504-507"
doi: 10.1126/science.1127647
summary: Shows that deep autoencoders trained layer by layer learn low-dimensional codes that work better than PCA as a tool to reduce the dimensionality of data.
aliases: [hintonsalakhutdinov]
review: draft
---

## What it shows

- Trains deep autoencoders with a small central layer to reconstruct high-dimensional input vectors, using layer-wise pretraining of restricted Boltzmann machines to initialize the weights and then fine-tuning the whole network (abstract and Fig. 1).
- Reports low-dimensional codes that reconstruct curves, MNIST digits, Olivetti faces and a corpus of news stories better than principal components analysis, and that the document codes allow fast retrieval (abstract and Figs. 2–4).
- Reports that layer-wise pretraining also helps a MNIST classification network, reaching 1.2% error with a 784-500-500-2000-10 network (text after Fig. 4).

## Limits

- The paper is empirical: it reports these reconstructions and the classification result, not a theorem about when pretraining helps.
- It does not give a convergence guarantee for the pretraining or for the fine-tuning.