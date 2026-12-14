---
type: paper
title: "Scaling Up Models and Data with t5x and seqio"
authors: [Adam Roberts, Hyung Won Chung, Anselm Levskaya, Gaurav Mishra, James Bradbury, Daniel Andor, Sharan Narang, Brian Lester, Colin Gaffney, Afroz Mohiuddin, Curtis Hawthorne, Aitor Lewkowycz, Alex Salcianu, Marc van Zee, Jacob Austin, Sebastian Goodman, Livio Baldini Soares, Haitang Hu, Sasha Tsvyashchenko, Aakanksha Chowdhery, Jasmijn Bastings, Jannis Bulian, Xavier Garcia, Jianmo Ni, Andrew Chen, Kathleen Kenealy, Jonathan H. Clark, Stephan Lee, Dan Garrette, James Lee-Thorp, Colin Raffel, Noam Shazeer, Marvin Ritter, Maarten Bosma, Alexandre Passos, Jeremy Maitin-Shepard, Noah Fiedel, Mark Omernick, Brennan Saeta, Ryan Sepassi, Alexander Spiridonov, Joshua Newlan, Andrea Gesmundo]
year: 2022
venue: arXiv preprint
arxiv: "2203.17189"
summary: Describes t5x, a JAX library for training and evaluating Transformer language models with parameter, activation and data parallelism on TPUs, and seqio, a task-based library for reproducible data pipelines.
review: draft
---

## What it shows

- Presents t5x, a JAX/Flax library for pretraining and finetuning Transformer language models, which uses the XLA GSPMD partitioner through jax.pjit to shard parameters, activations and data over TPUs, with Gin-based configuration and TensorStore-based checkpointing (Sections 1, 2).
- Presents seqio, a library whose task-based API packages a data source, preprocessing and metrics into a Task, combines Tasks into mixtures with user-provided mixing rates, and can prepare deterministic, globally shuffled pipelines (Section 3).
- Reports that the libraries were used at Google to train models with hundreds of billions of parameters on datasets with multiple terabytes of training data, and releases T5, T5.1.1, mT5 and ByT5 model implementations with checkpoints, plus a decoder-only configuration compatible with LaMDA (Abstract, Section 4).

## Limits

The paper is a software system paper: it reports no new model or training result of its own, and its adoption numbers are internal to Google. It does not describe any particular released checkpoint beyond the T5-family implementations it lists.
