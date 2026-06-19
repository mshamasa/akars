This is a compiler that will take in a yaml file and spit out react code.
The idea here is that LLMs will eventually consume a rules file that tell it how we want the yaml file.

Rules for how I like to write code:
1. files ideally 100 lines with a max 125 lines of code.
  1. if files go beyond 125, break into multiple files and group in directories if need be
2. I prefer not doing if/else cases instead:
  1. I would like to just do if with early returns if possible


