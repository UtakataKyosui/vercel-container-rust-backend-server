import { renderToStaticMarkup } from 'react-dom/server';
import { expect, it } from 'vite-plus/test';

import Error from '../pages/Error';

it('renders the HTTP status and error message as text', () => {
    const html = renderToStaticMarkup(<Error error={{ status: 404, message: 'Page <missing>' }} />);

    expect(html).toContain('>404<');
    expect(html).toContain('>Page &lt;missing&gt;<');
});
