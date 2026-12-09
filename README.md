## Rhyming Game File Generator
Generate a JSON file (name is rhyme_words.json) usable for a rhyming game. The game itself is in the sodacan repository
and uses this json file.
### Audience
Designed for seniors to play in a group setting.
### Objective
The general idea is for the application to present a random "seed" word that has at least 10 rhyming words
and then let the players guess the words rhyming with the seed word.

### Game Play
A `Next Word` button begins play. The application selects a random seed word. Each rhyming word in the group is displayed with 
underscores instead of the letters of the word.

A Guess field and `Guess` button allow the player to type in a guess. If the guessed word rhymes with the seed word, 
that word is then revealed in the word list. If not, the guessed word is added to a list of misses at the bottom
of the page.

A `Hint` button is also provided which will reveal one letter of the first rhyming word not yet 
revealed. Subsequent presses will reveal more letters until that word is complete. The application 
will then begin revealing letters of the next unrevealed rhyming word for each press of the hint button.

A `Reveal All` button will reveal all rhyming words not already revealed.

### JSON file format
```
{
"NATION", ["CARNATION", "SALUTATION", ...],
},
```
### Perfect Rhymes Only
This game is limited to perfect rhymes. This prevents homophones such as OUR and HOUR from rhyming. 

### How It Works
A rhyming group is determined by matching on the last stressed vowel sound and any remaining consonent sounds in the word.
Word spelling is not considered.

Some rhyming groups are very large. Some are small. Any group with only one word is excluded. 
FYI: ORANGE and SYRINGE don't rhyme cleanly because the stresses on the last syllable don't match.
(OR-ange vs sy-RINGE).

To keep the list of rhymes within common American English words, this program uses two files:
* cmudict-0.7b
* full_data_elp_perfect_rhymes.csv

The first file contains the pronunciation of all words. 

The second file contains a subset of the second file. 
This program further filters this file by
excluding words with less than two perfect rhyming words and words that rhyme with more than 100
other words. This yields a list of the seed words that will be used to create the output json file.

Each "seed word" in the second file is then used to find all rhyming words for that seed word.

### Game Layout

#### At start of play
`Guess the words that rhyme with the seed word.`
[Next Word]

#### After the Next Word button is pressed
`Guess the words that rhyme with the seed word.`
[Next Word]

`_ _ _ _ _ _ _ _ _ _ _ _ _ _` [Guess]  [Hint] [Reveal All]

Rhyming Words

` _ _ _ _ _ _ _ _ _ | C A R N A T I O N | _ _ _ _ _ _ _ _ _ _ _ _ _ | _ _ _ _ _ _ |_ _ _ _ _ _`

Missed words
` No missed words
`

#### After `SALUTE` is typed into the guess field and the guess button is pressed
`Guess the words that rhyme with the seed word.`
[Next Word]

`SALUTE` [Guess]   [Hint] [Reveal All]

Rhyming Words

` _ _ _ _ _ _ _ _ _ | C A R N A T I O N | _ _ _ _ _ _ _ _ _ _ _ _ _ | _ _ _ _ _ _ |_ _ _ _ _ _`

Missed words
`S A L U T E `

#### After `NATION` is typed into the guess field and the guess button is pressed
`Guess the words that rhyme with the seed word.`
[Next Word]

`NATION` [Guess]   [Hint] [Reveal All]

Rhyming Words

` _ _ _ _ _ _ _ _ _ | C A R N A T I O N | _ _ _ _ _ _ _ _ _ _ _ _ _ | N A T I O N |_ _ _ _ _ _`

Missed words
`S A L U T E `

#### After Hint button is pressed
`Guess the words that rhyme with the seed word.`
[Next Word]

`_ _ _ _ _ _ _ _ _ _ _ _ _ _` [Guess]   [Hint] [Reveal All]

Rhyming Words

` A _ _ _ _ _ _ _ _ | C A R N A T I O N | _ _ _ _ _ _ _ _ _ _ _ _ _ | N A T I O N |_ _ _ _ _ _`

Missed words
`S A L U T E `

