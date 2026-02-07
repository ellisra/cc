#include <ctype.h>
#include <stdio.h>
#include <string.h>

long int get_file_size(FILE* stream) {
    fseek(stream, 0L, SEEK_END);
    long int size = ftell(stream);

    return size;
}

long int get_num_lines(FILE* stream) {
    long lines = 0;
    while (!feof(stream)) {
        if (fgetc(stream) == '\n') {
            lines++;
        }
    }

    return lines;
}

long int get_num_words(FILE* stream) {
    long words = 0;
    int in_word = 0;
    int c;

    while ((c = fgetc(stream)) != EOF) {
        if (isspace(c)) {
            in_word = 0;
        } else if (!in_word) {
            in_word = 1;
            words++;
        }
    }

    return words;
}

int main(int argc, char* argv[]) {
    if (argc != 3) {
        printf("Usage: wcc -[FLAG] [FILENAME]\n");
        return -1;
    }

    FILE* stream = fopen(argv[2], "rb");
    if (stream == NULL) {
        printf("File cannot be opened\n");
        return -1;
    }

    if (strcmp(argv[1], "-c") == 0)
        printf("- bytes: %ld\n", get_file_size(stream));
    if (strcmp(argv[1], "-l") == 0)
        printf("- lines: %ld\n", get_num_lines(stream));
    if (strcmp(argv[1], "-w") == 0)
        printf("- words: %ld\n", get_num_words(stream));

    fclose(stream);
    return 0;
}
