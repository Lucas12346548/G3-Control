/* Faux installateur pour l'essai de mise à jour : il note sa ligne de commande. */
#include <windows.h>
#include <stdio.h>
#include <string.h>
int main(void) {
    char chemin[MAX_PATH];
    GetModuleFileNameA(0, chemin, MAX_PATH);
    strcat(chemin, ".lance.txt");
    FILE *f = fopen(chemin, "w");
    if (!f) return 1;
    fputs(GetCommandLineA(), f);
    fclose(f);
    return 0;
}
