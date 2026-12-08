<template>
  <main class="h-screen w-screen flex flex-col bg-white dark:bg-gray-900 text-gray-900 dark:text-gray-100 transition-colors duration-200 overflow-hidden font-sans">

    <header class="flex-shrink-0 px-8 py-4 border-b border-gray-200 dark:border-gray-800 flex justify-between items-center bg-gray-50 dark:bg-gray-900">
      <div class="flex items-baseline gap-3">
        <h1 class="text-2xl font-black tracking-tight text-blue-600 dark:text-blue-400">
          PhotoRec GUI
        </h1>
        <span class="text-[11px] font-bold px-2 py-0.5 rounded-full bg-gray-200 dark:bg-gray-800 text-gray-500 dark:text-gray-400">
          v{{ appVersion }}
        </span>
        <p class="text-gray-500 dark:text-gray-400 text-xs font-medium uppercase tracking-widest hidden sm:block">
          Récupération de données simplifiée
        </p>
      </div>

      <button @click="toggleDarkMode" class="relative inline-flex h-7 w-14 items-center rounded-full bg-gray-200 dark:bg-gray-700 transition-colors focus:outline-none focus:ring-2 focus:ring-blue-500 focus:ring-offset-2 dark:focus:ring-offset-gray-900 shadow-inner">
        <span class="sr-only">Changer le thème</span>
        <span :class="isDarkMode ? 'translate-x-7 bg-blue-500' : 'translate-x-1 bg-white'" class="inline-flex h-6 w-6 transform items-center justify-center rounded-full shadow transition-transform duration-200 ease-in-out">
            <svg v-if="!isDarkMode" xmlns="http://www.w3.org/2000/svg" class="h-4 w-4 text-yellow-500" viewBox="0 0 20 20" fill="currentColor"><path fill-rule="evenodd" d="M10 2a1 1 0 011 1v1a1 1 0 11-2 0V3a1 1 0 011-1zm4 8a4 4 0 11-8 0 4 4 0 018 0zm-.464 4.95l.707.707a1 1 0 001.414-1.414l-.707-.707a1 1 0 00-1.414 1.414zm2.12-10.607a1 1 0 010 1.414l-.706.707a1 1 0 11-1.414-1.414l.707-.707a1 1 0 011.414 0zM17 11a1 1 0 100-2h-1a1 1 0 100 2h1zm-7 4a1 1 0 011 1v1a1 1 0 11-2 0v-1a1 1 0 011-1zM5.05 6.464A1 1 0 106.465 5.05l-.708-.707a1 1 0 00-1.414 1.414l.707.707zm1.414 8.486l-.707.707a1 1 0 01-1.414-1.414l.707-.707a1 1 0 011.414 1.414zM4 11a1 1 0 100-2H3a1 1 0 000 2h1z" clip-rule="evenodd" /></svg>
            <svg v-else xmlns="http://www.w3.org/2000/svg" class="h-4 w-4 text-white" viewBox="0 0 20 20" fill="currentColor"><path d="M17.293 13.293A8 8 0 016.707 2.707a8.001 8.001 0 1010.586 10.586z" /></svg>
        </span>
      </button>
    </header>

    <!-- Bandeau de mise a jour -->
    <div v-if="updateVersion" class="flex-shrink-0 px-8 py-2 bg-blue-600 text-white text-sm flex items-center justify-between gap-4">
      <span>La version <b>{{ updateVersion }}</b> de PhotoRec GUI est disponible.</span>
      <span class="flex items-center gap-3">
        <button @click="openRelease" class="underline underline-offset-2 font-bold hover:no-underline">Télécharger</button>
        <button @click="updateVersion = ''" class="opacity-70 hover:opacity-100 font-bold">✕</button>
      </span>
    </div>

    <div class="flex-1 overflow-y-auto">
      <div class="max-w-5xl mx-auto p-8">

        <!-- ================= ECRAN DE CONFIGURATION ================= -->
        <section v-if="phase === 'idle'" class="space-y-8 animate-fade-in">

          <!-- 1. SOURCE -->
          <div class="space-y-3">
            <div class="flex items-center justify-between">
              <label class="text-sm font-bold uppercase tracking-wider text-gray-500 dark:text-gray-400">1. Disque source</label>
              <button @click="refreshSources" :disabled="loadingSources" class="text-xs font-bold text-blue-600 dark:text-blue-400 hover:underline disabled:opacity-50">
                {{ loadingSources ? 'Détection...' : 'Actualiser' }}
              </button>
            </div>

            <div v-if="loadingSources && !sources.length" class="text-sm text-gray-500 dark:text-gray-400 italic py-6">
              Recherche des disques...
            </div>

            <div v-else class="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-4 gap-3">
              <div v-for="source in volumes" :key="source.device"
                   @click="selectSource(source)"
                   :class="['cursor-pointer relative p-4 rounded-xl border-2 transition-all flex flex-col gap-2 group',
                            isSelected(source) ? 'border-blue-500 bg-blue-50 dark:bg-blue-900/20 shadow-md' : 'border-gray-200 dark:border-gray-800 hover:border-blue-300 dark:hover:border-gray-600 bg-white dark:bg-gray-800']">
                <div class="flex items-center justify-between">
                  <svg xmlns="http://www.w3.org/2000/svg" :class="['h-6 w-6', isSelected(source) ? 'text-blue-500' : 'text-gray-400 dark:text-gray-500 group-hover:text-blue-400']" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 8h14M5 8a2 2 0 110-4h14a2 2 0 110 4M5 8v10a2 2 0 002 2h10a2 2 0 002-2V8m-9 4h4" /></svg>
                  <span v-if="source.removable" class="text-[10px] font-bold uppercase px-1.5 py-0.5 rounded bg-amber-100 text-amber-700 dark:bg-amber-900/40 dark:text-amber-300">USB</span>
                </div>
                <div>
                  <span class="block font-black text-lg leading-tight">{{ source.display }}</span>
                  <span class="block text-xs font-semibold text-gray-600 dark:text-gray-300 truncate">{{ source.label || 'Sans nom' }}</span>
                  <span class="block text-[11px] text-gray-500 dark:text-gray-500 truncate">{{ source.model }}</span>
                </div>
                <div class="text-[11px] text-gray-500 dark:text-gray-400">
                  {{ formatSize(source.total_space) }}<span v-if="source.free_space"> · {{ formatSize(source.free_space) }} libres</span>
                </div>
                <div v-if="isSelected(source)" class="absolute -top-2 -right-2 bg-blue-500 text-white rounded-full p-1 shadow-sm">
                  <svg xmlns="http://www.w3.org/2000/svg" class="h-3 w-3" viewBox="0 0 20 20" fill="currentColor"><path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd" /></svg>
                </div>
              </div>
            </div>

            <!-- Disques entiers -->
            <div v-if="physical.length" class="pt-2">
              <p class="text-[11px] font-bold uppercase tracking-wider text-gray-400 dark:text-gray-600 mb-2">
                Disques entiers (avancé) — analyse tout le disque, partitions comprises
              </p>
              <div class="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-4 gap-3">
                <div v-for="source in physical" :key="source.device"
                     @click="selectSource(source)"
                     :class="['cursor-pointer relative p-3 rounded-xl border-2 transition-all',
                              isSelected(source) ? 'border-purple-500 bg-purple-50 dark:bg-purple-900/20 shadow-md' : 'border-gray-200 dark:border-gray-800 hover:border-purple-300 dark:hover:border-gray-600 bg-white dark:bg-gray-800']">
                  <div class="flex items-center gap-2 mb-1">
                    <svg xmlns="http://www.w3.org/2000/svg" :class="['h-5 w-5', isSelected(source) ? 'text-purple-500' : 'text-gray-400']" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 7v10c0 2.21 3.582 4 8 4s8-1.79 8-4V7M4 7c0 2.21 3.582 4 8 4s8-1.79 8-4M4 7c0-2.21 3.582-4 8-4s8 1.79 8 4" /></svg>
                    <span class="font-bold text-sm">{{ source.display }}</span>
                  </div>
                  <span class="block text-[11px] text-gray-500 dark:text-gray-400 truncate">{{ source.model }}</span>
                  <span class="block text-[11px] text-gray-400 dark:text-gray-500">{{ formatSize(source.total_space) }}</span>
                </div>
              </div>
            </div>

            <!-- Image disque -->
            <div class="pt-2 flex flex-wrap items-center gap-3">
              <button @click="chooseImage" class="text-xs font-bold px-3 py-2 rounded-lg border-2 border-dashed border-gray-300 dark:border-gray-700 text-gray-600 dark:text-gray-400 hover:border-blue-400 hover:text-blue-600 dark:hover:text-blue-400 transition-colors">
                + Analyser une image disque (.img, .dd, .iso, .raw)
              </button>
              <span v-if="imagePath" class="inline-flex items-center gap-2 text-xs font-bold px-3 py-2 rounded-lg bg-purple-100 dark:bg-purple-900/30 text-purple-700 dark:text-purple-300">
                {{ imageName }}
                <button @click="clearImage" class="opacity-60 hover:opacity-100">✕</button>
              </span>
            </div>
          </div>

          <!-- 2. DESTINATION -->
          <div class="space-y-3">
            <div class="flex items-center justify-between">
              <label class="text-sm font-bold uppercase tracking-wider text-gray-500 dark:text-gray-400">2. Destination de sauvegarde</label>
              <span v-if="destVolume" class="text-xs font-semibold" :class="lowSpace ? 'text-amber-600 dark:text-amber-400' : 'text-gray-500 dark:text-gray-400'">
                {{ formatSize(destVolume.free_space) }} libres sur {{ destVolume.display }}
              </span>
            </div>
            <div class="flex items-stretch w-full shadow-sm rounded-xl overflow-hidden border-2 focus-within:border-blue-500 focus-within:ring-4 focus-within:ring-blue-500/20 transition-all"
                 :class="sameDisk ? 'border-red-400 dark:border-red-700' : 'border-gray-200 dark:border-gray-800'">
              <input type="text" v-model="targetDir" placeholder="Cliquez sur l'icône pour choisir un dossier..."
                     class="flex-1 p-4 bg-white dark:bg-gray-800 text-gray-900 dark:text-gray-100 outline-none" />
              <button @click="chooseFolder" class="px-6 bg-gray-100 dark:bg-gray-800 border-l-2 border-gray-200 dark:border-gray-700 hover:bg-blue-50 dark:hover:bg-gray-700 text-blue-600 dark:text-blue-400 font-bold flex items-center gap-2 transition-colors">
                <svg xmlns="http://www.w3.org/2000/svg" class="h-6 w-6" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M3 7v10a2 2 0 002 2h14a2 2 0 002-2V9a2 2 0 00-2-2h-6l-2-2H5a2 2 0 00-2 2z" /></svg>
                Parcourir
              </button>
            </div>
          </div>

          <!-- 3. MODE -->
          <div class="space-y-3">
            <label class="text-sm font-bold uppercase tracking-wider text-gray-500 dark:text-gray-400">3. Mode d'analyse</label>
            <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
              <label :class="['cursor-pointer relative p-5 rounded-xl border-2 transition-all duration-300 flex items-start gap-4', scanMode === 'default' ? 'border-blue-500 bg-blue-50/50 dark:bg-blue-900/10' : 'border-gray-200 dark:border-gray-800 bg-white dark:bg-gray-800 hover:border-gray-300 dark:hover:border-gray-700']">
                <input type="radio" v-model="scanMode" value="default" class="hidden">
                <div :class="['p-3 rounded-lg', scanMode === 'default' ? 'bg-blue-500 text-white' : 'bg-gray-100 dark:bg-gray-700 text-gray-400']">
                  <svg xmlns="http://www.w3.org/2000/svg" class="h-6 w-6" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M13 10V3L4 14h7v7l9-11h-7z" /></svg>
                </div>
                <div>
                  <span class="font-bold block text-lg mb-1">Mode Rapide</span>
                  <span class="text-sm text-gray-500 dark:text-gray-400 leading-tight">Photos, vidéos et documents courants.</span>
                </div>
              </label>

              <label :class="['cursor-pointer relative p-5 rounded-xl border-2 transition-all duration-300 flex items-start gap-4', scanMode === 'custom' ? 'border-purple-500 bg-purple-50/50 dark:bg-purple-900/10' : 'border-gray-200 dark:border-gray-800 bg-white dark:bg-gray-800 hover:border-gray-300 dark:hover:border-gray-700']">
                <input type="radio" v-model="scanMode" value="custom" class="hidden">
                <div :class="['p-3 rounded-lg', scanMode === 'custom' ? 'bg-purple-500 text-white' : 'bg-gray-100 dark:bg-gray-700 text-gray-400']">
                  <svg xmlns="http://www.w3.org/2000/svg" class="h-6 w-6" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 6V4m0 2a2 2 0 100 4m0-4a2 2 0 110 4m-6 8a2 2 0 100-4m0 4a2 2 0 110-4m0 4v2m0-6V4m6 6v10m6-2a2 2 0 100-4m0 4a2 2 0 110-4m0 4v2m0-6V4" /></svg>
                </div>
                <div>
                  <span class="font-bold block text-lg mb-1">Mode Expert</span>
                  <span class="text-sm text-gray-500 dark:text-gray-400 leading-tight">Choix des types de fichiers, systèmes Linux.</span>
                </div>
              </label>
            </div>

            <div v-if="scanMode === 'custom'" class="bg-gray-50 dark:bg-gray-800/50 rounded-xl p-6 border border-gray-200 dark:border-gray-700 space-y-5 animate-fade-in-down">
              <div>
                <label class="text-xs font-bold uppercase tracking-wider text-gray-500 mb-2 block">Format du disque source</label>
                <div class="flex gap-2">
                  <button @click="isExtFs = false" :class="['flex-1 py-2 rounded-lg text-sm font-bold transition-all border', !isExtFs ? 'bg-white dark:bg-gray-700 border-gray-300 dark:border-gray-600 text-gray-900 dark:text-white shadow-sm' : 'border-transparent text-gray-500 hover:bg-gray-200 dark:hover:bg-gray-700']">Windows / Mac</button>
                  <button @click="isExtFs = true" :class="['flex-1 py-2 rounded-lg text-sm font-bold transition-all border', isExtFs ? 'bg-white dark:bg-gray-700 border-gray-300 dark:border-gray-600 text-gray-900 dark:text-white shadow-sm' : 'border-transparent text-gray-500 hover:bg-gray-200 dark:hover:bg-gray-700']">Linux (Ext)</button>
                </div>
              </div>
              <div>
                <label class="text-xs font-bold uppercase tracking-wider text-gray-500 mb-3 block">Fichiers ciblés</label>
                <div class="grid grid-cols-2 sm:grid-cols-4 gap-3">
                  <label v-for="ext in extensionChoices" :key="ext"
                         :class="['flex items-center gap-3 p-3 rounded-lg border transition-all cursor-pointer', selectedExtensions.includes(ext) ? 'bg-white dark:bg-gray-700 border-purple-400 text-gray-900 dark:text-white shadow-sm' : 'bg-transparent border-gray-200 dark:border-gray-700 text-gray-500']">
                    <input type="checkbox" :value="ext" v-model="selectedExtensions" class="w-4 h-4 text-purple-600 rounded">
                    <span class="uppercase font-bold text-sm">{{ extensionLabels[ext] || ext }}</span>
                  </label>
                </div>
              </div>
            </div>
          </div>

          <!-- Avertissements -->
          <div v-if="sameDisk" class="rounded-xl p-4 text-sm border bg-red-50 dark:bg-red-900/20 border-red-300 dark:border-red-800 text-red-700 dark:text-red-300">
            <b>Destination impossible :</b> elle se trouve sur le disque que tu veux analyser. Choisis un dossier sur un autre disque pour ne pas écraser tes données.
          </div>
          <div v-else-if="lowSpace" class="rounded-xl p-4 text-sm border bg-amber-50 dark:bg-amber-900/20 border-amber-300 dark:border-amber-800 text-amber-800 dark:text-amber-200">
            <b>Espace disque faible :</b> il reste {{ formatSize(destVolume?.free_space || 0) }} sur la destination. Une récupération complète peut demander beaucoup plus.
          </div>

          <!-- Lancer -->
          <div class="sticky bottom-0 -mx-8 px-8 py-4 bg-white/95 dark:bg-gray-900/95 backdrop-blur border-t border-gray-200 dark:border-gray-800">
            <button @click="askStart" :disabled="!canStart"
                    class="w-full bg-blue-600 hover:bg-blue-700 disabled:bg-gray-300 dark:disabled:bg-gray-700 disabled:cursor-not-allowed text-white font-bold py-4 rounded-xl transition-all shadow-lg hover:shadow-blue-500/30 text-lg flex justify-center items-center gap-2">
              Lancer la récupération
            </button>
          </div>
        </section>

        <!-- ================= ECRAN DE PROGRESSION ================= -->
        <section v-else class="max-w-3xl mx-auto mt-6 space-y-6 text-center animate-fade-in">
          <div>
            <h2 class="text-3xl font-black mb-2">{{ phaseTitle }}</h2>
            <p class="text-gray-500 dark:text-gray-400 font-medium">{{ currentStatus }}</p>
          </div>

          <div v-if="phase === 'error'" class="bg-red-50 dark:bg-red-900/20 border border-red-200 dark:border-red-800 text-red-700 dark:text-red-300 rounded-xl p-4 text-sm text-left whitespace-pre-line">
            {{ scanError }}
          </div>

          <template v-if="phase !== 'error'">
            <div class="relative w-full h-12 bg-gray-200 dark:bg-gray-800 rounded-full overflow-hidden shadow-inner">
              <div class="h-full bg-blue-500 transition-all duration-500 ease-out" :style="{ width: Math.max(scanProgress, 1) + '%' }"></div>
              <div class="absolute inset-0 flex items-center justify-center text-xl font-black text-gray-900 dark:text-white mix-blend-overlay">
                {{ scanProgress }}%
              </div>
            </div>

            <div class="grid grid-cols-2 sm:grid-cols-4 gap-3 text-left">
              <div class="bg-gray-50 dark:bg-gray-800 rounded-xl p-4 border border-gray-200 dark:border-gray-700">
                <p class="text-[11px] font-bold uppercase tracking-wider text-gray-500 dark:text-gray-400">Fichiers</p>
                <p class="text-2xl font-black text-blue-500">{{ filesRecovered.toLocaleString('fr-FR') }}</p>
              </div>
              <div class="bg-gray-50 dark:bg-gray-800 rounded-xl p-4 border border-gray-200 dark:border-gray-700">
                <p class="text-[11px] font-bold uppercase tracking-wider text-gray-500 dark:text-gray-400">Vitesse</p>
                <p class="text-2xl font-black">{{ speed > 0 ? speed.toFixed(0) : '—' }} <span class="text-sm font-bold text-gray-400">Mo/s</span></p>
              </div>
              <div class="bg-gray-50 dark:bg-gray-800 rounded-xl p-4 border border-gray-200 dark:border-gray-700">
                <p class="text-[11px] font-bold uppercase tracking-wider text-gray-500 dark:text-gray-400">Passe</p>
                <p class="text-2xl font-black">{{ scanPass }}<span class="text-sm font-bold text-gray-400">/1</span></p>
              </div>
              <div class="bg-gray-50 dark:bg-gray-800 rounded-xl p-4 border border-gray-200 dark:border-gray-700">
                <p class="text-[11px] font-bold uppercase tracking-wider text-gray-500 dark:text-gray-400">Restant</p>
                <p class="text-2xl font-black">{{ eta || '—' }}</p>
              </div>
            </div>

            <p v-if="scanTotalSectors" class="text-xs text-gray-500 dark:text-gray-400 font-mono">
              secteur {{ scanSector.toLocaleString('fr-FR') }} / {{ scanTotalSectors.toLocaleString('fr-FR') }}
              · {{ elapsedText }} écoulées
            </p>
          </template>

          <div class="pt-2 space-y-3">
            <button v-if="phase === 'running'" @click="stopRecovery" class="w-full bg-red-100 hover:bg-red-500 text-red-600 hover:text-white font-bold py-4 rounded-xl transition-all border border-red-200 hover:border-red-500">
              Arrêter l'analyse
            </button>

            <template v-else>
              <button @click="openFolderDir" class="w-full bg-green-500 hover:bg-green-600 text-white font-bold py-4 rounded-xl transition-all shadow-lg shadow-green-500/20 text-lg flex items-center justify-center gap-2">
                📂 Accéder aux fichiers
              </button>
              <button @click="resetApp" class="w-full bg-gray-200 dark:bg-gray-800 hover:bg-gray-300 dark:hover:bg-gray-700 text-gray-800 dark:text-white font-bold py-4 rounded-xl transition-all">
                Nouvelle analyse
              </button>
            </template>

            <button @click="openLog" class="text-xs font-bold text-gray-500 dark:text-gray-400 hover:text-blue-600 dark:hover:text-blue-400 underline underline-offset-2">
              Voir le journal détaillé
            </button>
          </div>
        </section>

      </div>
    </div>

    <!-- ================= MODALE DE CONFIRMATION ================= -->
    <div v-if="showConfirm" class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-6" @click.self="showConfirm = false">
      <div class="bg-white dark:bg-gray-800 rounded-2xl shadow-2xl max-w-lg w-full p-6 space-y-4 animate-fade-in">
        <h3 class="text-xl font-black">Lancer la récupération ?</h3>
        <dl class="text-sm space-y-2">
          <div class="flex justify-between gap-4">
            <dt class="text-gray-500 dark:text-gray-400">Source</dt>
            <dd class="font-bold text-right">{{ activeSource?.display }} <span class="font-normal">{{ activeSource?.label }}</span></dd>
          </div>
          <div class="flex justify-between gap-4">
            <dt class="text-gray-500 dark:text-gray-400">Destination</dt>
            <dd class="font-bold text-right break-all">{{ targetDir }}</dd>
          </div>
          <div class="flex justify-between gap-4">
            <dt class="text-gray-500 dark:text-gray-400">Mode</dt>
            <dd class="font-bold">{{ scanMode === 'default' ? 'Rapide' : 'Expert' }}</dd>
          </div>
        </dl>
        <p class="text-xs text-amber-700 dark:text-amber-300 bg-amber-50 dark:bg-amber-900/20 border border-amber-200 dark:border-amber-800 rounded-lg p-3">
          Ne débranche pas le disque pendant l'analyse. Une analyse complète peut prendre plusieurs heures ; tu peux l'arrêter à tout moment.
        </p>
        <div class="flex gap-3 pt-2">
          <button @click="showConfirm = false" class="flex-1 bg-gray-200 dark:bg-gray-700 hover:bg-gray-300 dark:hover:bg-gray-600 font-bold py-3 rounded-xl transition-all">Annuler</button>
          <button @click="confirmStart" class="flex-1 bg-blue-600 hover:bg-blue-700 text-white font-bold py-3 rounded-xl transition-all">Démarrer</button>
        </div>
      </div>
    </div>

    <!-- ================= MODALE JOURNAL ================= -->
    <div v-if="showLog" class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-6" @click.self="showLog = false">
      <div class="bg-white dark:bg-gray-900 rounded-2xl shadow-2xl max-w-4xl w-full h-[70vh] flex flex-col overflow-hidden">
        <div class="flex items-center justify-between px-5 py-3 border-b border-gray-200 dark:border-gray-800">
          <h3 class="font-black">Journal PhotoRec</h3>
          <div class="flex items-center gap-3">
            <button @click="copyLog" class="text-xs font-bold text-blue-600 dark:text-blue-400 hover:underline">{{ copied ? 'Copié !' : 'Copier' }}</button>
            <button @click="showLog = false" class="font-bold text-gray-400 hover:text-gray-700 dark:hover:text-gray-200">✕</button>
          </div>
        </div>
        <pre class="flex-1 overflow-auto p-4 text-[11px] leading-relaxed font-mono text-gray-700 dark:text-gray-300 whitespace-pre-wrap">{{ logLines.join('\n') || 'Journal vide.' }}</pre>
      </div>
    </div>

  </main>
</template>

<script setup lang="ts">
import { ref, computed, watch, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getVersion } from "@tauri-apps/api/app";
import { open } from "@tauri-apps/plugin-dialog";

// --- TYPES ---

interface SourceInfo {
  kind: "volume" | "physical";
  device: string;
  display: string;
  label: string;
  model: string;
  total_space: number;
  free_space: number;
  disk_index: number;
  removable: boolean;
}

interface ProgressPayload {
  percentage: number;
  files: number;
  eta: string;
  pass: number;
  sector: number;
  total_sectors: number;
  speed_mbps: number;
  elapsed_secs: number;
}

type Phase = "idle" | "running" | "done" | "stopped" | "error";

// --- THEME ---

const isDarkMode = ref(
  localStorage.getItem("darkMode") === "true" ||
    (localStorage.getItem("darkMode") === null &&
      window.matchMedia("(prefers-color-scheme: dark)").matches)
);

function toggleDarkMode() {
  isDarkMode.value = !isDarkMode.value;
  localStorage.setItem("darkMode", isDarkMode.value.toString());
  applyTheme();
}

function applyTheme() {
  document.documentElement.classList.toggle("dark", isDarkMode.value);
}

// --- SOURCES ---

const sources = ref<SourceInfo[]>([]);
const selectedDevice = ref<string>(localStorage.getItem("photorec_source") || "");
const imagePath = ref<string>("");
const loadingSources = ref(false);

const volumes = computed(() => sources.value.filter((s) => s.kind === "volume"));
const physical = computed(() => sources.value.filter((s) => s.kind === "physical"));

const activeSource = computed<SourceInfo | null>(() => {
  if (imagePath.value) {
    return {
      kind: "volume",
      device: imagePath.value,
      display: imageName.value,
      label: "Image disque",
      model: "",
      total_space: 0,
      free_space: 0,
      disk_index: -1,
      removable: false,
    };
  }
  return sources.value.find((s) => s.device === selectedDevice.value) || null;
});

const imageName = computed(() => imagePath.value.split(/[\\/]/).pop() || imagePath.value);

function isSelected(source: SourceInfo) {
  return !imagePath.value && selectedDevice.value === source.device;
}

function selectSource(source: SourceInfo) {
  selectedDevice.value = source.device;
  imagePath.value = "";
}

async function refreshSources() {
  loadingSources.value = true;
  try {
    sources.value = await invoke<SourceInfo[]>("get_sources");
    if (!sources.value.some((s) => s.device === selectedDevice.value)) {
      selectedDevice.value = sources.value[0]?.device || "";
    }
  } catch (error) {
    console.error("Erreur disques:", error);
  } finally {
    loadingSources.value = false;
  }
}

async function chooseImage() {
  try {
    const selected = await open({
      multiple: false,
      title: "Choisir une image disque",
      filters: [{ name: "Images disque", extensions: ["img", "dd", "raw", "iso", "bin", "dsk", "001"] }],
    });
    if (selected && typeof selected === "string") {
      imagePath.value = selected;
    }
  } catch (error) {
    console.error("Erreur sélection image", error);
  }
}

function clearImage() {
  imagePath.value = "";
}

// --- DESTINATION ---

const targetDir = ref(localStorage.getItem("photorec_targetDir") || "");
watch(targetDir, (value) => localStorage.setItem("photorec_targetDir", value));

const destVolume = computed<SourceInfo | null>(() => {
  const letter = targetDir.value.match(/^[a-zA-Z]:/);
  if (!letter) return null;
  const drive = letter[0].toUpperCase();
  return volumes.value.find((v) => v.display.toUpperCase() === drive) || null;
});

const sameDisk = computed(() => {
  const source = activeSource.value;
  const dest = destVolume.value;
  if (!source || !dest) return false;
  if (source.disk_index < 0 || dest.disk_index < 0) return false;
  return source.disk_index === dest.disk_index;
});

const lowSpace = computed(() => {
  const dest = destVolume.value;
  const source = activeSource.value;
  if (!dest || !source || source.total_space === 0) return false;
  if (sameDisk.value) return false;
  return dest.free_space > 0 && dest.free_space < source.total_space * 0.05;
});

async function chooseFolder() {
  try {
    const selected = await open({
      directory: true,
      multiple: false,
      title: "Sélectionner le dossier de destination",
    });
    if (selected && typeof selected === "string") {
      targetDir.value = selected;
    }
  } catch (error) {
    console.error("Erreur lors de la sélection du dossier", error);
  }
}

// --- MODE D'ANALYSE ---

const extensionChoices = ["jpg", "png", "mov", "pdf", "doc", "zip", "txt", "mp3"];
const extensionLabels: Record<string, string> = { mov: "VIDÉO" };

const defaultExtensions = () => [...extensionChoices];

const scanMode = ref<"default" | "custom">(
  (localStorage.getItem("photorec_scanMode") as "default" | "custom") || "default"
);
const isExtFs = ref(localStorage.getItem("photorec_isExtFs") === "true");
const selectedExtensions = ref<string[]>(loadExtensions());

function loadExtensions(): string[] {
  try {
    const raw = localStorage.getItem("photorec_extensions");
    if (!raw) return defaultExtensions();
    const parsed = JSON.parse(raw);
    return Array.isArray(parsed) ? parsed : defaultExtensions();
  } catch {
    return defaultExtensions();
  }
}

watch(scanMode, (value) => localStorage.setItem("photorec_scanMode", value));
watch(isExtFs, (value) => localStorage.setItem("photorec_isExtFs", value.toString()));
watch(selectedExtensions, (value) => localStorage.setItem("photorec_extensions", JSON.stringify(value)), {
  deep: true,
});

// --- ETAT DU SCAN ---

const phase = ref<Phase>("idle");
const scanError = ref("");
const scanProgress = ref(0);
const filesRecovered = ref(0);
const currentStatus = ref("Prêt à scanner");
const scanPass = ref(0);
const scanSector = ref(0);
const scanTotalSectors = ref(0);
const speed = ref(0);
const eta = ref("");
const elapsedSecs = ref(0);

const phaseTitle = computed(() => {
  switch (phase.value) {
    case "done": return "Mission Accomplie !";
    case "stopped": return "Analyse interrompue";
    case "error": return "Oups, un problème...";
    default: return "Analyse en cours...";
  }
});

const elapsedText = computed(() => {
  const total = elapsedSecs.value;
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const seconds = total % 60;
  return `${hours}h${minutes.toString().padStart(2, "0")}m${seconds.toString().padStart(2, "0")}s`;
});

const canStart = computed(() => !!activeSource.value && !!targetDir.value && !sameDisk.value);

function formatSize(bytes: number): string {
  if (!bytes) return "—";
  const gb = bytes / 1e9;
  if (gb >= 100) return `${gb.toFixed(0)} Go`;
  if (gb >= 1) return `${gb.toFixed(1)} Go`;
  return `${(bytes / 1e6).toFixed(0)} Mo`;
}

// --- LANCEMENT ---

const showConfirm = ref(false);

function askStart() {
  if (!canStart.value) return;
  showConfirm.value = true;
}

async function confirmStart() {
  showConfirm.value = false;
  const source = activeSource.value;
  if (!source || !targetDir.value) return;

  let finalExts = [...selectedExtensions.value];
  let finalIsExt = isExtFs.value;

  if (scanMode.value === "default") {
    finalExts = defaultExtensions();
    finalIsExt = false;
  } else if (finalExts.length === 0) {
    scanError.value = "Veuillez sélectionner au moins un type de fichier.";
    return;
  }

  scanProgress.value = 0;
  filesRecovered.value = 0;
  scanError.value = "";
  scanPass.value = 0;
  scanSector.value = 0;
  scanTotalSectors.value = 0;
  speed.value = 0;
  eta.value = "";
  elapsedSecs.value = 0;
  currentStatus.value = "Initialisation du moteur...";
  phase.value = "running";

  try {
    await invoke("run_photorec", {
      drive: source.device.replace("\\\\.\\", "").replace(":", ""),
      device: source.device,
      targetDir: targetDir.value,
      isExt: finalIsExt,
      extensions: finalExts,
    });
  } catch (error) {
    phase.value = "error";
    scanError.value = String(error);
    currentStatus.value = "L'analyse n'a pas pu démarrer.";
  }
}

async function stopRecovery() {
  currentStatus.value = "Interruption en cours...";
  try {
    await invoke("stop_photorec");
  } catch (error) {
    currentStatus.value = "Impossible d'arrêter l'analyse : " + error;
  }
}

async function openFolderDir() {
  try {
    await invoke("open_folder", { path: targetDir.value });
  } catch (error) {
    console.error("Impossible d'ouvrir le dossier", error);
  }
}

function resetApp() {
  phase.value = "idle";
  scanProgress.value = 0;
  filesRecovered.value = 0;
  scanError.value = "";
  currentStatus.value = "Prêt à scanner";
  refreshSources();
}

// --- JOURNAL ---

const showLog = ref(false);
const logLines = ref<string[]>([]);
const copied = ref(false);

async function openLog() {
  try {
    logLines.value = await invoke<string[]>("get_scan_log");
  } catch {
    logLines.value = [];
  }
  showLog.value = true;
}

async function copyLog() {
  try {
    await navigator.clipboard.writeText(logLines.value.join("\n"));
    copied.value = true;
    setTimeout(() => (copied.value = false), 1500);
  } catch {
    copied.value = false;
  }
}

// --- MISE A JOUR ---

const appVersion = ref("");
const updateVersion = ref("");

async function checkUpdates() {
  try {
    const res = await fetch(
      "https://api.github.com/repos/UnlimitedPM/PhotoRec-GUI/releases/latest",
      { headers: { Accept: "application/vnd.github+json" } }
    );
    if (!res.ok) return;
    const data = await res.json();
    const latest = String(data.tag_name || "").replace(/^v/, "");
    if (latest && appVersion.value && compareVersions(latest, appVersion.value) > 0) {
      updateVersion.value = latest;
    }
  } catch {
    // Pas de réseau : on ignore silencieusement
  }
}

function compareVersions(a: string, b: string): number {
  const pa = a.split(".").map((n) => parseInt(n, 10) || 0);
  const pb = b.split(".").map((n) => parseInt(n, 10) || 0);
  for (let i = 0; i < Math.max(pa.length, pb.length); i++) {
    const diff = (pa[i] || 0) - (pb[i] || 0);
    if (diff !== 0) return diff;
  }
  return 0;
}

async function openRelease() {
  try {
    await invoke("open_release_page", {
      url: `https://github.com/UnlimitedPM/PhotoRec-GUI/releases/tag/v${updateVersion.value}`,
    });
  } catch (error) {
    console.error(error);
  }
}

// --- DEMARRAGE ---

onMounted(async () => {
  applyTheme();

  try {
    appVersion.value = await getVersion();
  } catch {
    appVersion.value = "";
  }

  await refreshSources();
  checkUpdates();

  await listen<ProgressPayload>("photorec-progress", (event) => {
    const payload = event.payload;
    scanProgress.value = payload.percentage;
    filesRecovered.value = payload.files;
    scanPass.value = payload.pass;
    scanSector.value = payload.sector;
    scanTotalSectors.value = payload.total_sectors;
    speed.value = payload.speed_mbps;
    eta.value = payload.eta;
    elapsedSecs.value = payload.elapsed_secs;
    currentStatus.value = `Temps restant estimé : ${payload.eta}`;
  });

  await listen("photorec-done", () => {
    phase.value = "done";
    scanProgress.value = 100;
    currentStatus.value = "Scan terminé. Données sécurisées.";
  });

  await listen("photorec-stopped", () => {
    phase.value = "stopped";
    currentStatus.value = "Analyse arrêtée. Les fichiers déjà récupérés sont conservés.";
  });

  await listen<{ message: string }>("photorec-failed", (event) => {
    phase.value = "error";
    scanError.value = event.payload.message;
    currentStatus.value = "L'analyse s'est arrêtée sur une erreur.";
  });
});
</script>

<style>
@keyframes fadeInUp {
  from { opacity: 0; transform: translateY(10px); }
  to { opacity: 1; transform: translateY(0); }
}
@keyframes fadeInDown {
  from { opacity: 0; transform: translateY(-10px); }
  to { opacity: 1; transform: translateY(0); }
}
.animate-fade-in { animation: fadeInUp 0.3s ease-out forwards; }
.animate-fade-in-down { animation: fadeInDown 0.3s ease-out forwards; }
.mix-blend-overlay { mix-blend-mode: overlay; }
</style>
