---
type: paper
title: "Apertus: Democratizing Open and Compliant LLMs for Global Language Environments"
authors: [Project Apertus, Alejandro Hernández-Cano, Alexander Hägele, Allen Hao Huang, Angelika Romanou, Antoni-Joan Solergibert, Barna Pasztor, Bettina Messmer, Dhia Garbaya, Eduard Frank Ďurech, Ido Hakimi, Juan García Giraldo, Mete Ismayilzada, Negar Foroutan, Skander Moalla, Tiancheng Chen, Vinko Sabolčec, Yixuan Xu, Michael Aerni, Badr AlKhamissi, Inés Altemir Mariñas, Mohammad Hossein Amani, Matin Ansaripour, Ilia Badanin, Harold Benoit, Emanuela Boros, Nicholas Browning, Fabian Bösch, Maximilian Böther, Niklas Canova, Camille Challier, Clement Charmillot, Jonathan Coles, Jan Deriu, Arnout Devos, Lukas Drescher, Daniil Dzenhaliou, Maud Ehrmann, Dongyang Fan, Simin Fan, Silin Gao, Miguel Gila, María Grandury, Diba Hashemi, Alexander Hoyle, Jiaming Jiang, Mark Klein, Andrei Kucharavy, Anastasiia Kucherenko, Frederike Lübeck, Roman Machacek, Theofilos Manitaras, Andreas Marfurt, Kyle Matoba, Simon Matrenok, Henrique Mendonça, Fawzi Roberto Mohamed, Syrielle Montariol, Luca Mouchel, Sven Najem-Meyer, Jingwei Ni, Gennaro Oliva, Matteo Pagliardini, Elia Palme, Andrei Panferov, Léo Paoletti, Marco Passerini, Ivan Pavlov, Auguste Poiroux, Kaustubh Ponkshe, Nathan Ranchin, Javi Rando, Mathieu Sauser, Jakhongir Saydaliev, Muhammad Ali Sayfiddinov, Marian Schneider, Stefano Schuppli, Marco Scialanga, Andrei Semenov, Kumar Shridhar, Raghav Singhal, Anna Sotnikova, Alexander Sternfeld, Ayush Kumar Tarun, Paul Teiletche, Jannis Vamvas, Xiaozhe Yao, Hao Zhao, Alexander Ilic, Ana Klimovic, Andreas Krause, Caglar Gulcehre, David Rosenthal, Elliott Ash, Florian Tramèr, Joost VandeVondele, Livio Veraldi, Martin Rajman, Thomas Schulthess, Torsten Hoefler, Antoine Bosselut, Martin Jaggi, Imanol Schlag]
year: 2025
venue: "arXiv preprint"
arxiv: "2509.14233"
summary: Introduces the Apertus suite of 8B and 70B open-weight, open-data language models, their compliant pretraining corpus of 15T tokens over 1811 languages, and their post-training.
review: draft
---

## What it shows

- The Apertus suite is a dense decoder-only Transformer at two scales, 8B and 70B parameters, pretrained on 15T tokens, with grouped-query attention, RoPE, RMSNorm, pre-normalization, QK-norm, untied input and output embeddings, no bias terms and the xIELU activation in the feed-forward blocks.
- The 70B model has 80 layers, a width of 8192, a feed-forward width of 43008, 64 query heads and 8 key and value heads, and a context of 65536 tokens after a long-context extension from 4096.
- Pretraining used the AdEMAMix optimizer, the warmup-stable-decay schedule with a 1-sqrt cooldown, a batch size raised from 8.4M to 16.8M tokens for the 70B and from 4.2M to 8.4M for the 8B, and the goldfish loss, which masks a random 2% of the tokens from the next-token objective to suppress verbatim memorization.
- The pretraining corpus is drawn from FineWeb-2 and English web crawls, code and mathematical datasets, and covers 1811 languages. Robots.txt opt-outs are applied retroactively, with the permissions as of January 2025, to all datasets; the toxicity filter is applied in nine languages to FineWeb-2 and FineWeb but not to code, math, [[FineWeb-Edu]] or DCLM-Edu; and PII is anonymized in the web data but not in the math and code data.
- Post-training is supervised finetuning on a mixture of about 3.8 million examples, followed by an alignment stage with the QRPO algorithm.

## Limits

- The models are language-only: the report says that they can process text and no other modality.
- The report reports that the 70B run showed no significant difference in the loss slope at the onset of the cooldown and no large jump in benchmarks, and says that it is unclear why (Section 2.6).
- The FP8 experiment was made on the 8B run in its later stages; after 300B tokens of FP8 training the loss rose, and the run was rolled back and continued in BF16 (Appendix D).
