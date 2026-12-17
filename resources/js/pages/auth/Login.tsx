import { Button, Card, Heading, Input, Text } from '@fluxui-dev/react';
import { Form, Head } from '@inertiajs/react';

interface Props {
    ssoEnabled: boolean;
}

export default function Login({ ssoEnabled }: Props) {
    return (
        <>
            <Head title="Log in" />

            <div className="flex min-h-screen items-center justify-center p-6">
                <Card className="w-full max-w-md space-y-6">
                    <div className="text-center">
                        <Heading size="xl" level={1}>
                            Lab software
                        </Heading>
                        <Text>Please log in to continue.</Text>
                    </div>

                    {ssoEnabled ? (
                        <Button href="/login/sso" variant="primary" className="w-full">
                            Log in with SSO
                        </Button>
                    ) : (
                        <Form action="/login" method="post" resetOnError={['password']} className="space-y-6">
                            <Input label="Username" name="username" autoComplete="username" required autoFocus />
                            <Input
                                label="Password"
                                name="password"
                                type="password"
                                autoComplete="current-password"
                                required
                            />
                            <Button type="submit" variant="primary" className="w-full">
                                Log in
                            </Button>
                        </Form>
                    )}
                </Card>
            </div>
        </>
    );
}
