---
type: paper
title: "The LAMBADA dataset: Word prediction requiring a broad discourse context"
authors: [Denis Paperno, Germán Kruszewski, Angeliki Lazaridou, Quan Ngoc Pham, Raffaella Bernardi, Sandro Pezzelle, Marco Baroni, Gemma Boleda, Raquel Fernández]
year: 2016
venue: "Proceedings of the 54th Annual Meeting of the Association for Computational Linguistics (Volume 1: Long Papers)"
arxiv: "1606.06031"
doi: 10.18653/v1/P16-1144
summary: "Introduces LAMBADA, a collection of narrative passages whose last word is guessable by humans from the whole passage but not from its last sentence, as a word-prediction benchmark for broad discourse context."
review: draft
---

## What it shows

- Defines the LAMBADA dataset: passages of at least 50 tokens of context and a target sentence whose last word (the target word) two consecutive human subjects guessed exactly from the whole passage while no subject among ten, with three guesses each, could provide it from the last sentence alone; the dataset has 10,022 passages, 4,869 development and 5,153 test, from novels of the Book Corpus disjoint from the 2,662 novels of the training partition.
- Reports that none of the language models it tested (an RNN, an LSTM, n-gram models with and without cache, a Memory Network, and CBOW baselines) exceeded 1.6% accuracy on the test set, while three of them reached about 19–22% on an unfiltered control set of the same shape from the same test novels.

## Limits

- The modeling experiments are explicitly a preliminary proof of concept: the authors say better results might follow from more extensive tuning, and the models were tested with a vocabulary restricted to the 60K most frequent training words.
- The paper does not state how the target word should be matched beyond exact match of the crowdsourced guess, nor anything about later variants of the dataset.
