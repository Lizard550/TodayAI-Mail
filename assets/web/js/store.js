const Store = (() => {
  const state = {
    view: 'mail',
    session: { connected: false, email: '', tunnel: null },
    messages: [],
    selected: null,
    logs: [],
    settings: null,
    models: [],
    accounts: [],
    selectedModel: '',
    loaded: false,
    error: null,
  };

  const listeners = new Set();

  function get() {
    return state;
  }

  function subscribe(fn) {
    listeners.add(fn);
    return () => listeners.delete(fn);
  }

  function set(patch) {
    Object.assign(state, patch);
    emit();
  }

  function emit() {
    listeners.forEach((fn) => fn(state));
  }

  async function loadSession() {
    try {
      const data = await GmailAPI.session();
      set({ session: data, error: null });
    } catch (err) {
      set({ session: { connected: false, email: '', tunnel: null } });
    }
  }

  // The account map comes from the server file, so loading it never
  // makes the server call Today. Tab switches render from this state.
  async function loadAccounts() {
    try {
      const data = await GmailAPI.listAccounts();
      set({ accounts: data.accounts || [] });
    } catch (err) {
      set({ accounts: [] });
    }
  }

  async function loadModels() {
    try {
      const data = await GmailAPI.listModels();
      set({ models: data.models || [], selectedModel: data.selected || '' });
    } catch (err) {
      set({ models: [], selectedModel: '' });
    }
  }

  async function loadSettings() {
    try {
      const data = await GmailAPI.settings();
      set({ settings: data, error: null });
    } catch (err) {
      set({ settings: null, error: err.message });
    }
  }

  return { get, subscribe, set, loadSession, loadAccounts, loadModels, loadSettings };
})();

window.Store = Store;
