---
type: paper
title: "Nemotron-4 340B Technical Report"
authors: ["Nvidia", ":", "Bo Adler", "Niket Agarwal", "Ashwath Aithal", "Dong H. Anh", "Pallab Bhattacharya", "Annika Brundyn", "Jared Casper", "Bryan Catanzaro", "Sharon Clay", "Jonathan Cohen", "Sirshak Das", "Ayush Dattagupta", "Olivier Delalleau", "Leon Derczynski", "Yi Dong", "Daniel Egert", "Ellie Evans", "Aleksander Ficek", "Denys Fridman", "Shaona Ghosh", "Boris Ginsburg", "Igor Gitman", "Tomasz Grzegorzek", "Robert Hero", "Jining Huang", "Vibhu Jawa", "Joseph Jennings", "Aastha Jhunjhunwala", "John Kamalu", "Sadaf Khan", "Oleksii Kuchaiev", "Patrick LeGresley", "Hui Li", "Jiwei Liu", "Zihan Liu", "Eileen Long", "Ameya Sunil Mahabaleshwarkar", "Somshubra Majumdar", "James Maki", "Miguel Martinez", "Maer Rodrigues de Melo", "Ivan Moshkov", "Deepak Narayanan", "Sean Narenthiran", "Jesus Navarro", "Phong Nguyen", "Osvald Nitski", "Vahid Noroozi", "Guruprasad Nutheti", "Christopher Parisien", "Jupinder Parmar", "Mostofa Patwary", "Krzysztof Pawelec", "Wei Ping", "Shrimai Prabhumoye", "Rajarshi Roy", "Trisha Saar", "Vasanth Rao Naik Sabavat", "Sanjeev Satheesh", "Jane Polak Scowcroft", "Jason Sewall", "Pavel Shamis", "Gerald Shen", "Mohammad Shoeybi", "Dave Sizer", "Misha Smelyanskiy", "Felipe Soares", "Makesh Narsimhan Sreedhar", "Dan Su", "Sandeep Subramanian", "Shengyang Sun", "Shubham Toshniwal", "Hao Wang", "Zhilin Wang", "Jiaxuan You", "Jiaqi Zeng", "Jimmy Zhang", "Jing Zhang", "Vivienne Zhang", "Yian Zhang", "Chen Zhu"]
year: 2024
venue: "arXiv preprint"
arxiv: "2406.11704"
summary: The technical report of the Nemotron-4 340B family, with the architecture, the pretraining data and training of the base model, its reward model and its alignment by supervised fine-tuning, DPO and reward-aware preference optimization.
review: draft
---

## What it shows

- The report releases three models, Nemotron-4-340B-Base, Nemotron-4-340B-Instruct and Nemotron-4-340B-Reward, under the NVIDIA Open Model License Agreement, sized to fit on a single DGX H100 with eight GPUs in FP8 precision (Abstract).
- Nemotron-4-340B-Base is a decoder-only Transformer with causal attention masks, rotary position embeddings, a SentencePiece tokenizer, squared ReLU activations, no bias terms, no dropout, untied input and output embeddings and grouped-query attention; it has 96 layers, a hidden dimension of 18432, 96 attention heads, 8 key and value heads, a sequence length of 4096 and a vocabulary of 256,000, with 9.4 billion embedding and 331.6 billion non-embedding parameters (Section 2.2, Table 1).
- The pretraining blend is 70% English natural language, 15% multilingual natural language in 53 languages and 15% source code in 43 programming languages, for 9 trillion tokens in all: 8 trillion of pretraining and 1 trillion of continued training (Section 2.1).
- The base model was trained on 768 DGX H100 nodes with 8-way tensor parallelism, 12-way pipeline parallelism and data parallelism that scales from 16 to 64 as the batch size is ramped up (Section 2.3, Table 2).
- The reward model replaces the final softmax of the base model with a linear head that predicts five HelpSteer attributes, and is trained on 10,000 human preference examples of HelpSteer2 (Section 3.1).
- The instruct model is aligned by a two-stage supervised fine-tuning, code first and then general, followed by preference fine-tuning with direct preference optimization and then with the report's reward-aware preference optimization for three iterations; over 98% of the alignment data is synthetically generated (Sections 3.2 and 3.3).

## Limits

- The report does not state the head dimension or the total parameter count; they are 18,432/96 = 192 and 9.4 + 331.6 = 341.0 billion. The normalization layer, the optimizer, the learning-rate schedule and the batch size of the released configuration are read from `model_config.yaml` of the released weights.
- The report describes the whole family; the architecture and the training numbers above are those of Nemotron-4-340B-Base.
- The arXiv record lists a colon as an author between NVIDIA and Bo Adler; the note keeps the record's list in its order, which is what `dlt verify` compares.
