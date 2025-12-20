export const storage = {
  save: (key: string, data: any) => {
    try {
      localStorage.setItem(`ricardo_${key}`, JSON.stringify(data));
    } catch (e) {
      console.error('Error saving to local storage', e);
    }
  },
  load: (key: string) => {
    try {
      const item = localStorage.getItem(`ricardo_${key}`);
      return item ? JSON.parse(item) : null;
    } catch (e) {
      console.error('Error loading from local storage', e);
      return null;
    }
  }
};
